# SnapForge user guide

SnapForge runs in the notification area (tray). Press a hotkey, or click a button on the floating capture toolbar, and the capture goes to the destination you picked.

*SnapForge is developed by [Zheer Khalid](https://zheer.dev).*

## Hotkeys

| Action | Default hotkey |
|---|---|
| Full screen (the monitor under the cursor; all monitors is an option) | `PrtSc` |
| Active window | `Alt+PrtSc` |
| Window / object under the cursor | `Shift+PrtSc` |
| Rectangular region | `Ctrl+PrtSc` |
| Freehand region | `Ctrl+Shift+PrtSc` |
| Scrolling window or area | `Ctrl+Alt+PrtSc` |
| Fixed-size region | `Ctrl+Shift+Alt+PrtSc` |
| Repeat last capture | *(unassigned)* |

You can reassign any hotkey in **Settings ▸ Hotkeys**, which also warns about conflicts. Recording, Capture Text, pinning and the screen tools have optional hotkeys there too. If Windows has mapped PrtSc to open the Snipping Tool, SnapForge still takes over PrtSc while **Take over the PrtSc key** is on (the default).

## Capture toolbar

- Drag image files (or `.sfcap` projects or videos) onto the toolbar to open them in the editor. Videos open in the video editor. When the toolbar is slid up at the top edge, dragging files onto its strip brings it down.
- Right-click the toolbar for **Toolbar Always Visible**, which stops it from sliding up at the top edge of the screen. The option is also in the tray menu and in Settings ▸ Toolbar.

## Inside a capture

| Mode | Keys and mouse |
|---|---|
| **Region** | Drag to select. A click without dragging selects the window under the cursor. **Tab** switches which corner you are dragging. **Arrow keys** move 1 px. **Ctrl+Z** or **right-click** starts over. **Esc** cancels. |
| **Freehand** | Hold the left button and draw around the area. |
| **Window / object** | Hover to highlight. Use the **mouse wheel** to step between a window and its inner controls. **Ctrl+click** selects several windows, objects or menus. A plain click or **Enter** finishes. |
| **Fixed size** | The rectangle follows the cursor. **Shift+arrows** resize it (with **Ctrl** too, in 10 px steps). **Space** or the **wheel** switches presets. Click to capture. |
| **Scrolling** | Click the scrollable window or control, or drag a custom area. SnapForge then scrolls and stitches automatically. Press **Esc** or click to stop early and keep what has been captured. |

The magnifier loupe shows the cursor position, the pixel color and the selection size. You can capture areas as small as 1×1 pixel.

## Output destinations

Choose a destination from the toolbar's **Output** button or the tray menu:

- Editor
- Draw
- Clipboard
- File (named automatically)
- Printer
- Email (opens your mail client with the image attached)
- Microsoft Word, Excel, PowerPoint or OneNote
- FTP/SFTP upload
- An external program

These options can be combined with any destination:

- **Preview in Editor First**: shows the capture in the editor, with a *Continue to …* button.
- **Also Copy to Clipboard**
- **Also Save to File (Auto-Save)**: every capture is saved straight away to the output folder, named by the file-name template (Settings ▸ File Name). When the capture opens in the editor, its tab is tied to that file, so **Save** updates it.
- **Add Date/Time Stamp**

## File names

Set the template in **Settings ▸ File Name** (the next counter value is there too). Tokens:

| Token | Meaning | Example |
|---|---|---|
| `$Y` `$M` `$D` | year, month, day | `2026` `03` `07` |
| `$H` `$N` `$S` | hour, minute, second | `09` `05` `02` |
| `###` | counter, zero-padded to the number of `#` (with optional daily reset) | `007` |
| `@` | one random character | `k` |
| `%USERNAME%` `%COMPUTERNAME%` | user and computer names | |
| `%DESKTOP%` `%DOCUMENTS%` `%PICTURES%` | folders (put them at the start for an absolute path) | |

The default template is `SnapForge_$Y-$M-$D_$H$N$S`, saved in `Pictures\SnapForge`. Existing files are never overwritten; SnapForge adds ` (2)`, ` (3)` and so on, also when several captures are taken within the same second.

## Command line

```text
SnapForge.exe --capture region --out clipboard
SnapForge.exe --capture fullscreen --file "C:\shots\screen.png"
SnapForge.exe --capture active --delay 3 --out file
SnapForge.exe --capture window --out draw
SnapForge.exe --open picture.png
SnapForge.exe --tray
SnapForge.exe --toolbar
SnapForge.exe --settings-dir "D:\SnapForgeSettings"
SnapForge.exe --bench
SnapForge.exe --help
```

- `--tray` starts without showing the toolbar; `--toolbar` shows it.
- `--file` needs an image file name (`.png`, `.jpg`, `.bmp`, `.gif`, `.tif`, `.tga`, `.pcx` or `.webp`).
- If SnapForge is already running, the command is forwarded to it. Relative file names are resolved in the folder you ran the command from.
- A capture from the command line that opens the editor leaves SnapForge running in the tray.

## Portable mode and settings

- Settings are stored in `%APPDATA%\SnapForge\settings.toml`.
- Put an empty `portable.flag` file next to `SnapForge.exe` to keep settings beside the EXE instead. The portable ZIP already includes it.
- Logs are kept in the `logs` subfolder.
- FTP passwords are encrypted with Windows DPAPI.
- `SnapForge.exe --uninstall-cleanup` removes the settings, the logs and the autostart entry.

## Draw tools

The editor's left palette holds every drawing tool. Annotations stay editable objects on top of the picture: select one to move it, drag its handles (Shift keeps the aspect ratio or snaps angles, Alt resizes from the centre), double-click text to edit it in place. The bar under the toolbar shows the properties of the active tool or of the selected objects (colors with swatches and an eye dropper, right-click a color box to pick from the screen; width, dash, arrowheads, line style, font with live previews up to 200 pt, shadow and outline, box and tail, saved style presets, align and order).

| Key | Tool | Key | Tool |
|---|---|---|---|
| `F2` | Select / move | `Shift+F2` | Callout |
| `F3` | Text | `Shift+F3` | Curve |
| `F4` | Arrow | `Shift+F4` | Polyline |
| `F5` | Line | `Shift+F5` | L-line |
| `F6` | Rectangle | `Shift+F6` | Polygon |
| `F7` | Ellipse | `Shift+F7` | Bracket |
| `F8` | Highlighter | `Shift+F8` | Line highlighter (hold Ctrl for a straight stroke) |
| `F9` | Step stamp | `Shift+F9` | Magnifier |
| `F10` | Blur | `Shift+F10` | Pixelate |
| `F11` | Eraser (mouse wheel changes the size) | `Shift+F11` | Fill |
| `F12` | Pencil | `Shift+F12` | Insert image |
| `Ctrl+F2` | Emoji | `Ctrl+F3` | 3D arrow |
| `Ctrl+F5` | Mouse pointer | | |

- `Tab` / `Shift+Tab` cycle through the tools in palette order. `F1` lists every shortcut.
- Right-click a palette tool and choose **Set as Default Tool**: the **Draw** destination opens captures with it.
- **Tool size.** The pointer shows how large the tool is at the current zoom: a ring the size of the tip for the pencil, the line highlighter, the eraser and the Clone Stamp, the outline of the stamp for the step tool, and a dot as thick as the stroke beside the crosshair for lines, arrows and shapes. Change the size with the slider in the properties bar (the number next to it still takes an exact value), or without leaving the picture:

  | Key | Action |
  |---|---|
  | `]` / `[` | Larger / smaller: pen and stroke width, eraser and Clone Stamp radius, step stamp size, blur / pixelate strength, font size of text and callouts |
  | `Alt+wheel` | The same, over the picture |
  | wheel | Eraser and Clone Stamp size (as before) |

  ![Pencil with the size ring, the size label and the width slider](screenshots/editor-brush-size.png)

  The new size is shown next to the pointer for a moment. When annotations are selected, the slider, the keys and `Alt+wheel` resize them instead (one undo step per drag or burst of key presses) and new objects of that kind follow. `Ctrl+wheel` zooms and `Shift+wheel` scrolls sideways, as everywhere.
- Pencil, line highlighter and eraser strokes are not selected after drawing, so the next stroke can start on top of the last one. Pick a stroke with the Select tool (`F2`) to move, restyle or delete it.
- Arrow keys move the selected annotations (with Shift, 10 px). `Ctrl+J` duplicates, `Del` deletes, `Ctrl+C` / `Ctrl+V` copy and paste them, `Ctrl+A` selects them all. Polylines and polygons end with a double-click, Enter or Esc.
- Pixel edits (effects, crop) and annotation edits share one undo history (`Ctrl+Z` / `Ctrl+Y`).
- Annotations follow the picture when you crop, resize, rotate or flip it, change the canvas or add a border. Text turns with the picture but is never mirrored; drag its round handle to turn it back. Step numbers stay upright. After a turn by any other angle than 90° steps, a blur becomes the upright box around the area it covered, so check what else it hides.
- **File ▸ Save Project (.sfcap)** (`Ctrl+Alt+S`) keeps the annotations editable; open a project with File ▸ Open or by dropping it on the editor. When you save an annotated image, an editable `.sfcap` copy is saved next to it; a project of that name that belongs to something else is kept, and the copy is called `name (2).sfcap` (setting `draw.autosave_project`, on by default; if that folder is read-only it goes to the `autosave` folder in the settings folder).
- Save, Copy, Print, Pin and *Continue to …* use the flattened picture; the original pixels are kept separately while you edit.

Image ▸ Resize to 25 / 50 / 75 / 200 % is on `Ctrl+1` … `Ctrl+4`. Effects apply to the selection when there is one. Make Color Transparent, Spotlight, Remove / Insert Strip and Watermark work directly on the canvas; the Clone Stamp tool takes its source from an Alt+click.

## Share-ready: Beautify, Hide Private Details, Read QR Code

The **Share-ready** group on the editor toolbar holds three tools for pictures you are about to send to someone.

- **Beautify** (`Ctrl+B`, Effects ▸ Beautify): places the picture on a padded background with rounded corners and a soft shadow.
  - *Background*: eight gradients, a solid color (pick it under *Solid color*), or transparent.
  - *Padding*, *Corner radius* and *Shadow* (0 turns the shadow off).
  - *Shape*: keep the picture's own shape, or pad the result to 16:9, 4:3, 1:1, 3:4 or 9:16.
  - The dialog shows a live preview; Apply is one undo step.
- **Hide Private Details** (`Ctrl+Shift+H`, Tools menu): SnapForge reads the text in the picture and covers what it finds.
  - Choose what to look for: e-mail addresses, phone numbers, payment card numbers.
  - Choose the cover: pixels, blur or a black bar. A black bar is the safest; pixels and blur are strong, but they are still made from the original pixels.
  - Each cover is an annotation: move it, resize it or delete it like any other. One Undo removes them all.
  - With a selection, only the selection is checked.
  - It uses the Windows text recognition of *Capture Text* and runs entirely on your PC. Text recognition can miss things (small or stylized text, handwriting), so look over the picture before you share it. Ordinary numbers such as dates, amounts, IP addresses and order numbers are left alone on purpose.
- **Read QR Code** (`Ctrl+Shift+Q`, Tools menu): shows the content of every QR code in the picture, or in the selection, with **Copy** and, for web addresses, **Open Link**. Only QR codes are read, not other barcodes.

## Capture History

SnapForge keeps your most recent captures so you can get one back, even if it only went to the clipboard.

- Open it from the tray menu (**Capture History…**), from the editor's Tools menu, or with `Ctrl+H` in the editor (the same key closes it).
- Type in the search box to filter by date, size, capture type, file name, or words that appear in the picture (the text is read in the background while the window is open).
- Click a capture (or press `Enter` in the search box) to open it in the editor; hold `Ctrl` to keep the history window open. Right-click for **Copy to clipboard**, **Show in folder** and **Remove from history**. **Save** asks for a file name for pictures that only the history keeps.
- Captures that were saved to a file (Auto-Save or the File destination) are listed from where they are; SnapForge never deletes your files. Other captures are kept as PNG files in the `history` folder inside the settings folder, and the oldest are removed when the limit is reached.
- **Settings ▸ Capture History** sets how many captures are kept (50 by default), whether their text is read, and turns the history off. **Clear history** removes the list and the copies SnapForge made.

## Screen recorder

Start a recording from the tray or toolbar menu (**Screen Recorder**), or with the optional hotkeys:

- Recording targets are full screen, a window, a region or a fixed-size region. Region and window recordings show the selection overlay first.
- The floating **control bar** shows the elapsed time and the audio level, with Pause and Stop. It never appears in the recording.
- **F5** toggles a smooth 2× zoom around the cursor while recording.
- Audio can come from the microphone, system sound (loopback) or both mixed. A webcam picture-in-picture, click highlights and click sounds are options in **Settings → Recorder**.
- Recordings are written crash-safe. After a power loss, SnapForge recovers the unfinished file at the next start.
- **Schedule Recording…** starts and stops a recording at set times and can put the PC to sleep afterwards.
- **Convert to MP4…** resizes and recompresses a video, or extracts its audio to MP3 or M4A.

## Video editor

Open it with **Video Editor…** or `SnapForge.exe --open video.mp4`.

| Key | Action |
|---|---|
| `Space` | Play / pause |
| `←` / `→` | Previous / next frame (`Shift`: 1 second) |
| `I` / `O` | Mark in / out |
| `Del` | Cut the marked range |
| `Ctrl+wheel` | Zoom the timeline |

- Drag the ends of the video track to trim.
- Add annotations from the left palette. Each shows as a bar on the annotation track; drag or resize the bar to change when the annotation is visible.
- Add zoom & pan keyframes and title cards.
- Export as MP4 or as an animated GIF. Projects are saved as `.sfvid`.

## Pin to Screen and Capture Text

- **Pin Region to Screen** keeps a capture floating above all windows.
  - Drag to move it, use the wheel to zoom, and `Ctrl+wheel` to change opacity.
  - `D` toggles draw mode (pen, text, steps), and `Ctrl+drag` on a border grows or crops the canvas.
  - Space and Enter actions are configurable. `Esc` or a double-click closes the pin.
- **Capture Text (OCR)**: select a region and the recognized text appears in an editable window. Choose the language from the recognizers installed in Windows, then copy all or part of the text. If the region contains a **QR code**, its content is shown first (this needs no OCR language). `Esc` closes the window.

## Screen tools

| Tool | Keys |
|---|---|
| Color picker | Click picks and copies the color. `Space` freezes, `+`/`−` zoom, arrow keys move 1 px. The fine-tune panel shows RGB/HSV values and recent colors. |
| Magnifier | Wheel zooms, arrow keys pan, `S` smooth, `N` negative, `M` lens/pane |
| Crosshair | Full-screen lines with a loupe. `Esc` or right-click closes it. |
| Focus | Dims everything but the cursor area. Wheel sets the size; `Ctrl+Shift+drag` pins an area. |
| Ruler | Drag to measure. `R` rotates, `U` changes units, `P` switches to the protractor, `C` calibrates (enter the screen diagonal), `Ctrl+C` copies the measurement. |
