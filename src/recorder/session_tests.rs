//! Whole recordings without capturing anything: drawn frames and silence go through the
//! real queues, mixer, encoder and finishing code. Covers leaving the app during a
//! recording and a recording that breaks off (encoder error, disk not writable).

use super::*;
use crate::settings::recorder::EncoderPreference;
use std::os::windows::io::AsRawHandle;
use std::path::Path;
use std::time::Instant;

const W: u32 = 320;
const H: u32 = 240;
const FPS: u32 = 30;
const LIMIT: Duration = Duration::from_secs(20);

/// What the made-up video source does.
#[derive(Clone, Copy, PartialEq)]
enum Source {
    Good,
    /// Hands over a sample without any data after this many frames.
    BreaksAfter(u64),
}

fn temp(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("snapforge-session-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("temp dir");
    d
}

/// NV12 with noise in it, so the file grows quickly.
fn frame(n: u64) -> Vec<u8> {
    let mut x = n as u32 * 7919 + 1;
    let mut v: Vec<u8> = (0..W * H)
        .map(|_| {
            x = x.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            16 + ((x >> 24) as u8 % 200)
        })
        .collect();
    v.resize((W * H * 3 / 2) as usize, 128);
    v
}

/// The part of `start_session_inner` after the screen and sound sources were opened.
fn start(dir: &Path, format: VideoFormat, source: Source) -> Result<journal::Journal> {
    assert!(STATE.compare_exchange(ST_IDLE, ST_STARTING, Ordering::AcqRel, Ordering::Acquire).is_ok());
    *FAILURE.lock().expect("failure") = None;
    mf::startup()?;
    let s = RecorderSettings { format, fps: FPS, encoder: EncoderPreference::Software, ..Default::default() };
    let final_path = dir.join("clip").with_extension(format.extension());
    let partial = if format == VideoFormat::Mp4 { journal::partial_for(&final_path) } else { final_path.clone() };
    let shared = Arc::new(Shared {
        mixer: Mutex::new(dsp::Mixer::new(2)),
        clock: Mutex::new(clock::MediaClock::new(i64::MAX / 4)),
    });
    let control = Arc::new(Control { stop: AtomicBool::new(false), stop_media: AtomicI64::new(i64::MAX) });
    let live = Arc::new(Live::new(Rect::new(0, 0, W as i32, H as i32)));
    let (tx, rx) = sync_channel::<EncMsg>(32);
    let (atx, arx) = sync_channel::<EncMsg>(64);
    let (encoder, _) = spawn_encoder((partial.clone(), s, W, H, FPS, true), None, rx, arx)?;
    let j = journal::Journal {
        partial,
        final_path,
        format: format.extension().into(),
        started: String::new(),
        pid: std::process::id(),
    };
    let journal_path = j.write(&dir.join("journals"))?;
    *shared.clock.lock().expect("clock") = clock::MediaClock::new(clock::qpc_hns());
    let (c, sh, l) = (control.clone(), shared.clone(), live.clone());
    let video = std::thread::spawn(move || {
        let _com = mf::ComGuard::mta();
        for n in 0u64.. {
            let t = clock::frame_time(n, FPS);
            while !c.stop.load(Ordering::Acquire)
                && sh.clock.lock().map(|c| c.media_now(clock::qpc_hns())).unwrap_or(0) < t
            {
                std::thread::sleep(Duration::from_millis(1));
            }
            if t >= c.stop_media.load(Ordering::Acquire) {
                break;
            }
            let sample = if source == Source::BreaksAfter(n) {
                // SAFETY: creates an empty sample (no buffer, no time).
                unsafe { windows::Win32::Media::MediaFoundation::MFCreateSample() }.expect("sample")
            } else {
                mf::memory_sample(&frame(n), t, clock::frame_time(1, FPS)).expect("sample")
            };
            if tx.send(EncMsg::Video(video::SendCom(sample))).is_err() {
                break;
            }
            l.frames.fetch_add(1, Ordering::Relaxed);
        }
    });
    let mixer_done = Arc::new(AtomicBool::new(false));
    let (sh, c, d) = (shared.clone(), control.clone(), mixer_done.clone());
    let mixer = std::thread::spawn(move || mixer_thread(sh, c, d, atx));
    *SESSION.lock().expect("session") = Some(Session {
        shared,
        control,
        live,
        audio_stop: Arc::new(AtomicBool::new(false)),
        mixer_done,
        video: Some(video),
        audio: Vec::new(),
        mixer: Some(mixer),
        encoder: Some(encoder),
        bar: None,
        journal: j.clone(),
        journal_path,
        format,
        fps: FPS,
        backend: "test",
        sleep_after: false,
    });
    Ok(j)
}

fn recording() {
    STATE.store(ST_RECORDING, Ordering::Release);
    if failed() {
        stop();
    }
}

fn journals(dir: &Path) -> usize {
    std::fs::read_dir(dir.join("journals")).map(|d| d.count()).unwrap_or(0)
}

/// Length in milliseconds of a file that really can be played.
fn playable_ms(p: &Path) -> i64 {
    let info = mf::probe(p).unwrap_or_else(|e| panic!("{} cannot be played: {e:#}", p.display()));
    let v = info.video().expect("a video stream");
    assert_eq!((v.width, v.height), (W, H));
    assert!(info.audio().is_some(), "a sound track");
    info.duration / 10_000
}

fn wait_idle() -> Duration {
    let t = Instant::now();
    while state() != State::Idle {
        assert!(t.elapsed() < LIMIT, "the recording did not stop by itself");
        std::thread::sleep(Duration::from_millis(5));
    }
    t.elapsed()
}

#[test]
#[ignore = "needs Media Foundation with an H.264 encoder (run with --ignored)"]
fn leaving_the_app_finishes_the_recording() {
    let _one = TEST_LOCK.lock();
    for (tag, format) in [("exit-mp4", VideoFormat::Mp4), ("exit-wmv", VideoFormat::Wmv)] {
        let dir = temp(tag);
        let j = start(&dir, format, Source::Good).expect("start");
        recording();
        std::thread::sleep(Duration::from_millis(1500));
        assert!(finish_before_exit(LIMIT));
        assert_eq!(state(), State::Idle);
        let ms = playable_ms(&j.final_path);
        assert!((1300..3500).contains(&ms), "{tag}: {ms} ms");
        assert_eq!(journals(&dir), 0, "nothing to recover at the next start");
        assert!(format != VideoFormat::Mp4 || !j.partial.exists());
        let _ = std::fs::remove_dir_all(&dir);
    }
}

#[test]
#[ignore = "needs Media Foundation with an H.264 encoder (run with --ignored)"]
fn leaving_waits_for_a_start_and_for_a_finish_in_progress() {
    let _one = TEST_LOCK.lock();
    // Exit while the recording is still starting.
    let dir = temp("exit-starting");
    let j = start(&dir, VideoFormat::Mp4, Source::Good).expect("start");
    let late = std::thread::spawn(|| {
        std::thread::sleep(Duration::from_millis(700));
        recording();
    });
    assert!(finish_before_exit(LIMIT));
    late.join().expect("start thread");
    assert!(playable_ms(&j.final_path) >= 500);
    assert_eq!(journals(&dir), 0);
    let _ = std::fs::remove_dir_all(&dir);

    // Exit right after Stop: the file is being finished on another thread.
    let dir = temp("exit-finishing");
    let j = start(&dir, VideoFormat::Mp4, Source::Good).expect("start");
    recording();
    std::thread::sleep(Duration::from_millis(800));
    stop();
    assert!(finish_before_exit(LIMIT));
    assert!(playable_ms(&j.final_path) >= 600);
    assert_eq!(journals(&dir), 0);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
#[ignore = "needs Media Foundation with an H.264 encoder (run with --ignored)"]
fn leaving_a_paused_recording_keeps_what_was_recorded() {
    let _one = TEST_LOCK.lock();
    let dir = temp("exit-paused");
    let j = start(&dir, VideoFormat::Mp4, Source::Good).expect("start");
    recording();
    std::thread::sleep(Duration::from_millis(1000));
    toggle_pause();
    std::thread::sleep(Duration::from_millis(1500));
    assert!(finish_before_exit(LIMIT));
    let ms = playable_ms(&j.final_path);
    assert!((800..1450).contains(&ms), "the pause is not in the file: {ms} ms");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
#[ignore = "needs Media Foundation with an H.264 encoder (run with --ignored)"]
fn an_encoder_error_ends_the_recording_and_keeps_the_file() {
    let _one = TEST_LOCK.lock();
    let dir = temp("encoder-error");
    let j = start(&dir, VideoFormat::Mp4, Source::BreaksAfter(150)).expect("start");
    recording();
    let took = wait_idle();
    assert!(took >= Duration::from_secs(4), "stopped before the error: {took:?}");
    let ms = playable_ms(&j.final_path);
    assert!(ms >= 1500, "only {ms} ms of 5 s were kept");
    assert_eq!(journals(&dir), 0);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
#[ignore = "needs Media Foundation with an H.264 encoder (run with --ignored)"]
fn an_error_while_starting_ends_the_recording_too() {
    let _one = TEST_LOCK.lock();
    let dir = temp("early-error");
    start(&dir, VideoFormat::Mp4, Source::BreaksAfter(3)).expect("start");
    std::thread::sleep(Duration::from_millis(700));
    assert!(failed(), "the encoder must have refused the frame by now");
    recording();
    wait_idle();
    assert!(finish_before_exit(LIMIT));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
#[ignore = "needs Media Foundation with an H.264 encoder (run with --ignored)"]
fn a_disk_that_stops_taking_data_ends_the_recording_and_keeps_the_file() {
    use windows::Win32::Foundation::HANDLE;
    use windows::Win32::Storage::FileSystem::LockFile;
    let _one = TEST_LOCK.lock();
    let dir = temp("disk-error");
    let j = start(&dir, VideoFormat::Mp4, Source::Good).expect("start");
    recording();
    std::thread::sleep(Duration::from_millis(3000));
    // From here on no byte can be added: the part of the file after its end is locked, so
    // each write fails as on a full disk.
    let f = std::fs::File::open(&j.partial).expect("open the running recording");
    let len = f.metadata().expect("len").len();
    // SAFETY: a valid handle, held open until after the unlock (closing it).
    unsafe { LockFile(HANDLE(f.as_raw_handle()), len as u32, 0, u32::MAX - len as u32, 0) }.expect("lock");
    let t = Instant::now();
    while state() == State::Recording {
        assert!(t.elapsed() < LIMIT, "still recording although nothing can be written");
        std::thread::sleep(Duration::from_millis(5));
    }
    drop(f);
    wait_idle();
    let ms = playable_ms(&j.final_path);
    assert!(ms >= 1000, "only {ms} ms were kept");
    assert_eq!(journals(&dir), 0);
    let _ = std::fs::remove_dir_all(&dir);
}
