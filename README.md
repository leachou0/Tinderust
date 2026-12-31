<div align="center">

<img src="docs/banner.png" alt="Tinderust" width="720">

<br>

<a href="../../releases/latest/download/Tinderust.exe"><img src="docs/btn-download.png" alt="Download" height="46"></a>
<a href="#how-to-use"><img src="docs/btn-usage.png" alt="How to use" height="46"></a>
<a href="#safety"><img src="docs/btn-safety.png" alt="Safety" height="46"></a>
<a href="#license"><img src="docs/btn-license.png" alt="License" height="46"></a>

<br><br>

<img src="docs/shot-photo.png" alt="Tinderust showing a photo, with folders on the left and Delete and Keep buttons beside the picture" width="860">

*Clean out your folders one swipe at a time. Left deletes, right keeps.*

</div>

## Features

- **Swipe, click or use the arrow keys.** Drag slowly or flick. Flick back to cancel.
- **See the file before you decide.** Photos, videos, sounds, PDFs and text files open right on the card. Videos and sounds have a volume slider.
- **Nothing is gone for good.** Deleted files go to the Recycle Bin, and Ctrl+Z puts them back.
- **Important folders are blocked.** Windows and installed apps cannot be opened. AppData, code projects and similar folders show a warning first. See [Safety](#safety).
- **Your folders on the left.** Downloads, Pictures, Videos, Music, Desktop and Documents, plus any you add.
- **Look ahead.** The strip at the bottom holds every file that is left, always in order. Scroll it with the mouse wheel, click a file to continue from there, or drag the line above it to make it bigger.
- **Sort and filter.** Newest, oldest or biggest first. Show only photos, videos, sounds or documents.
- **Themes.** Light, dark or the same as Windows, with six accent colors or your own.
- **Practice mode.** Try the app on Demo files first. Turn it off in Settings when you no longer need it.
- **One small .exe.** About 1.6 MB, written in Rust. Nothing to install.

<div align="center">
<img src="docs/shot-delete.png" alt="A card dragged to the left with a red Delete label" width="49%">
<img src="docs/shot-keep.png" alt="A card dragged to the right with a green Keep label" width="49%">
</div>

## Download

1. Get [`Tinderust.exe`](../../releases/latest/download/Tinderust.exe) from the latest release.
2. Open it. There is no installer.

The file is not code signed, so Windows may show "Windows protected your PC". Choose **More info**, then **Run anyway**.

Made for 64-bit Windows and tested on Windows 11. It needs the Microsoft WebView2 Runtime, which Windows 11 includes.

## How to use

1. Pick a folder on the left. Press **+** to add another one.
2. Swipe left to delete the file, or right to keep it.
3. Press the trash icon at the top to review what you deleted and put files back.
4. Empty the Recycle Bin when you want the space back.

To try it without risk, choose **Demo files** first. They are throwaway files made by the app.

| Key | Action |
| --- | --- |
| <kbd>←</kbd> | Delete (move to the Recycle Bin) |
| <kbd>→</kbd> | Keep |
| <kbd>Ctrl</kbd> + <kbd>Z</kbd> | Undo |
| <kbd>Space</kbd> | Play or pause |
| <kbd>↑</kbd> / <kbd>↓</kbd> | Skip 5 seconds forward or back |
| <kbd>M</kbd> | Sound on or off |
| <kbd>Ctrl</kbd> + <kbd>,</kbd> | Settings |

Holding an arrow key acts on one file only. Files inside subfolders are not shown.

<div align="center">
<img src="docs/shot-video.png" alt="A video playing on the card" width="49%">
<img src="docs/shot-review.png" alt="The list of deleted files, each with a Put back button" width="49%">
</div>

### Settings

Open **Settings** at the bottom left. Pick a theme and an accent color, or hide practice mode once you know the app.

<div align="center">
<img src="docs/shot-settings.png" alt="Settings with Light, Dark and Same as Windows themes and a row of accent colors" width="49%">
<img src="docs/shot-light.png" alt="The light theme with a blue accent" width="49%">
</div>

### File managers

- **RustyFiles:** if it replaces the Windows folder window, **+** opens its picker. If it opens your folders, **Show in folder** uses it too.
- **Arke:** the Windows folder window starts in the folder Arke shows, and **Show in folder** uses Arke if it opens your folders. This follows Arke's documentation and has not been tested with Arke itself.
- **Anything else:** the normal Windows folder window and File Explorer.

## Safety

Tinderust refuses to open:

- Windows, Program Files and other system folders, including the parts of AppData that belong to Windows
- a whole drive or another person's user folder
- network folders and removable drives, where deleted files may skip the Recycle Bin

It shows a warning first, and opens only if you agree:

- AppData, where apps keep their settings and data
- your whole user folder
- folders starting with a dot, such as `.ssh`
- code projects, such as folders with `.git` or `package.json`

Hidden, system, linked and online-only files are left out. If Windows cannot move a file to the Recycle Bin, the file stays where it is. A file that changed since you opened the folder is not deleted either.

The app has no account and no tracking, and it opens no network port. It keeps its settings in `%LOCALAPPDATA%\Tinderust`.

## License

[MIT](LICENSE). The interface font is [Inter](https://rsms.me/inter/), under the [SIL Open Font License](assets/inter-LICENSE.txt).

The look is inspired by the Prism download manager. Tinderust is not affiliated with Tinder, Prism, RustyFiles or Arke.
