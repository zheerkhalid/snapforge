# Changelog

All notable changes to SnapForge are listed here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow
[Semantic Versioning](https://semver.org/).

## [0.2.4] - 2026-12-23

### Fixed

- **Annotations now stay on the picture when you change its shape.** After rotating,
  flipping, resizing, changing the canvas or adding a border, shadow, caption or Beautify
  background, arrows, texts, blurs and all other annotations stayed at their old place and
  size. A blur could end up beside the private text it was hiding. They now move, turn and
  scale with the picture, also when a strip is cut out or put in, and when only a selection
  is flipped. Text turns too, but is never mirrored.
- Cropping left the marked area of a magnifier behind.
- One Undo takes back such a change together with its annotations, exactly as they were.
  With very large pictures the undo memory could keep only half of such a step.
- **Saving an annotated picture could overwrite an older project.** The editable `.sfcap`
  copy next to the picture replaced any file of the same name, for example your own project
  or the copy of another picture. It now gets a new name such as `shot (2).sfcap`. Saving
  the same picture again while it is open updates that copy.

### Added

- Text that was turned with the picture has a round handle to turn it back.

## [0.2.3] - 2026-12-23

### Fixed

Pictures

- **A picture opened from Capture History could be lost after saving.** Save wrote into the
  history's own copy, which is deleted when the history is full or cleared. Save now asks
  where to put the picture.
- Closing a saved picture right after pasting into it, or while moving a piece of it, lost
  that change without a question.
- When sending a picture to a file, program, printer, email or upload failed, the edited
  picture was gone. It now opens in the editor again.
- Exiting SnapForge while a capture was still being saved could lose the capture.
- Undo in the middle of a brush stroke mixed up the undo history.
- Drawing while a slow effect was running was wiped out by the result. SnapForge now keeps
  your drawing and asks you to apply the effect again.
- "Edit With" on a picture with annotations showed every annotation twice after the picture
  was loaded back.
- A damaged Capture History list made the whole history look empty. The list is now rebuilt
  from the kept pictures.
- Auto capture now tells you when it cannot save its pictures.
- After a graphics driver hang, every following capture waited five more seconds.

Recording

- **When the disk filled up or the encoder failed, SnapForge seemed to keep recording and
  then saved nothing.** It now stops at once, keeps everything recorded up to then and tells
  you why it stopped.
- Exiting SnapForge while a recording was starting or being finished left it unfinished.
- The PC could go to sleep in the middle of a recording.
- An interrupted recording on a drive that was not connected, or in a file that was in use,
  was given up. SnapForge now tries again at the next start.

Video editor

- Opening or dropping another video threw away unsaved changes to the current project
  without asking. Exiting SnapForge now asks about them too.
- Cancelling an export deleted the older file with the same name.

## [0.2.2] - 2026-12-19

### Changed

- Updated dependencies: security fixes. The user-interface toolkit is now egui 0.32, and
  the other dependencies are updated so that no dependency has a known security advisory
  or a withdrawn (yanked) version.
- Release files are built with `cargo build --locked`, so they match the `Cargo.lock` of
  the tagged source. (The 0.2.2 files were packaged locally and uploaded by hand; the
  GitHub Actions release workflow is disabled until Actions can run on the account.)

## [0.2.1] - 2026-12-05

### Changed

- **The capture toolbar now shows when you open SnapForge**, from the Start menu, a
  shortcut, or by opening SnapForge again while it is already running. It stays in view
  until you move the mouse over it once; after that it hides at the top edge as before
  (if "Always visible" is off).

### Fixed

- The toolbar could slide out of view about a second after SnapForge opened, so it looked
  as if nothing had started.
- A toolbar that had been hidden once stayed hidden at every later start.
- "When started with Windows: show the toolbar / tray only" in Settings was ignored:
  SnapForge always started in the tray. The start-up entry is updated the next time
  SnapForge starts with Windows.

## [0.2.0] - 2026-11-24

### Added

- **Beautify** (Effects menu, the ✨ button, or `Ctrl+B`): puts a screenshot on a padded
  background with rounded corners and a soft shadow, in one step. Choose one of eight
  gradients, a solid color or a transparent background, and optionally pad the result to
  16:9, 4:3, 1:1, 3:4 or 9:16. The preview updates as you change the values.
- **Hide Private Details** (Tools menu, the 🙈 button, or `Ctrl+Shift+H`): SnapForge reads
  the text in the picture and covers every e-mail address, phone number and payment card
  number it finds, with pixels, a blur or a black bar. Each cover is a normal annotation
  that you can move, resize or delete, and one Undo removes them all. With a selection,
  only the selection is checked. Everything happens on your PC.
- **Read QR Code** (Tools menu, the 🔳 button, or `Ctrl+Shift+Q`): shows what the QR codes
  in the picture (or in the selection) say, with Copy and Open Link buttons.
- **Capture Text also reads QR codes**: when the captured area contains a QR code, its
  content appears above the recognized text. This works even when no OCR language is
  installed.
- **Capture History** (Tools menu, tray menu, or `Ctrl+H` in the editor): the most recent captures are kept and can
  be found again, including captures that only went to the clipboard. Search by date,
  size, capture type, file name or by words that appear in the picture. Open a capture
  in the editor, copy it, show it in its folder or remove it. The number of captures kept
  (50 by default) and an off switch are in Settings ▸ Capture History.
- **Right-to-left names**: Kurdish, Arabic, Persian and Hebrew file names are drawn
  correctly (joined letters, right order) on the editor's tabs and in Capture History.
- A **Share-ready** group on the editor toolbar with Beautify, Hide Private Details and
  Read QR Code.
- `CHANGELOG.md` (this file).

### Changed

- **Exit asks first** when pictures in the editor have changes that were never saved.
  Closing the editor window only hides it, so these pictures used to be lost without a
  word when you chose Exit.
- Cropping a picture that has annotations is now **one Undo step** (it used to take two,
  and after the first one the annotations sat in the wrong place).
- A capture started from the command line that opens the editor now leaves a complete
  SnapForge running (tray icon, toolbar and hotkeys), not a half-started one.
- Relative paths given on the command line (`--open a.png`, `--file shot.png`) are
  resolved in the folder you ran the command from, also when SnapForge is already running.
- `--file` with a name that is not an image file (no or unknown extension) is rejected
  with a message, instead of saving nothing and reporting success.
- `scripts/package.ps1` and the installer script use `CARGO_TARGET_DIR` when it is set.

### Fixed

- **Captures taken within the same second no longer replace each other.** With the
  default file name (one name per second), repeated or scripted captures could get the
  same name, and the later one silently replaced the earlier one.
- **Effects on a pasted or moved piece that hangs over the edge of the picture** did
  nothing ("no change"). The selection is now cut to the picture when the piece is merged.
- **Edit ▸ Paste, the right-click Paste and the command palette** could not paste copied
  annotations (only `Ctrl+V` could).
- **Settings could be saved out of order** when several changes came close together, which
  could leave an older state on disk. Settings are also written when Windows shuts down or
  you sign out.
- **Capture Text window**: `Esc` closes the window again after you clicked Copy All, Copy
  Selected or Keep line breaks, and when recognition failed. A maximized window no longer
  overwrites the remembered window size.
- The `###` counter in file names no longer skips numbers when a capture is sent by
  e-mail, to an Office program or uploaded, or when a pin's Save As dialog is cancelled.
- User guide: the Hotkeys and File names sections described editing `settings.toml`;
  they now describe the Settings window. The README said full screen captures the
  "active" monitor; it is the monitor under the pointer.

## [0.1.3] - 2026-11-21

### Added

- Right-click the picture in the editor to copy it, paste, crop, save or pin it.
- Scrolling capture starts from the top of the page (can be turned off).

### Fixed

- Scrolling capture in browsers: a scroll that arrived late could join two screens with a
  red line. SnapForge now waits for the page to move and come to rest before each stitch.

## [0.1.2] - 2026-11-15

### Added

- The pointer shows the size of the drawing tool (ring, stamp outline or stroke dot).
- A size slider in the tool bar, and `[` / `]` or `Alt` + wheel to change the size.

### Changed

- Pencil, highlighter and eraser strokes are no longer selected after drawing, so the next
  stroke can start on top of the last one.

## [0.1.1] - 2026-11-15

### Added

- Drop pictures, `.sfcap` projects or videos on the capture toolbar to open them.
- *Toolbar Always Visible* option.
- *Also Save to File (Auto-Save)*: every capture is saved to the output folder, whatever
  the destination.

## [0.1.0] - 2026-11-15

First release: screen capture (region, window, freehand, scrolling, fixed size), image
editor with annotations and effects, screen recorder and video editor, pin to screen,
Capture Text (OCR), screen tools, installer and portable ZIP.

[0.2.2]: https://github.com/zheerkhalid/snapforge/releases/tag/v0.2.2
[0.2.1]: https://github.com/zheerkhalid/snapforge/releases/tag/v0.2.1
[0.2.0]: https://github.com/zheerkhalid/snapforge/releases/tag/v0.2.0
[0.1.3]: https://github.com/zheerkhalid/snapforge/releases/tag/v0.1.3
[0.1.2]: https://github.com/zheerkhalid/snapforge/releases/tag/v0.1.2
[0.1.1]: https://github.com/zheerkhalid/snapforge/releases/tag/v0.1.1
[0.1.0]: https://github.com/zheerkhalid/snapforge/releases/tag/v0.1.0
