<div align="center">

<img src="docs/banner.png" alt="Tinderust" width="720">

<br>

<a href="../../releases/latest/download/Tinderust-Setup.exe"><img src="docs/btn-download.png" alt="Download" height="46"></a>
<a href="#how-to-use"><img src="docs/btn-usage.png" alt="How to use" height="46"></a>
<a href="#safety"><img src="docs/btn-safety.png" alt="Safety" height="46"></a>
<a href="#license"><img src="docs/btn-license.png" alt="License" height="46"></a>

<br><br>

<img src="docs/shot-photo.png" alt="Tinderust showing a photo, with folders on the left and Delete and Keep buttons beside the picture" width="860">

*Clean out your folders one swipe at a time. Left deletes, right keeps.*

</div>

## Features

- **Swipe, click or use the arrow keys.** Drag slowly or flick. Flick back to cancel.
- **See the file before you decide.** Photos, videos, sounds, PDFs, Word, PowerPoint and Excel files open right on the card, and long ones scroll. See [What you can preview](#what-you-can-preview).
- **Nothing is gone for good.** Deleted files go to the Recycle Bin, and Ctrl+Z puts them back until you empty the bin.
- **Important folders are blocked.** Windows and installed apps cannot be opened. AppData, code projects and similar folders show a warning first. See [Safety](#safety).
- **Your folders on the left.** Downloads, Pictures, Videos, Music, Desktop and Documents, plus any you add.
- **Look ahead.** The strip at the bottom holds every file that is left, always in order. Scroll it with the mouse wheel, click a file to continue from there, or drag the line above it to make it bigger.
- **Remembers what you kept.** Files you keep stay hidden the next time you open the folder. See [Kept files](#kept-files).
- **Find duplicates.** Identical files side by side, and you pick which one stays. See [Duplicates](#duplicates).
- **Search and filter.** Search by name, or show only photos, videos, sounds, documents, files older than 6 months, files over 100 MB or old installers. Newest, oldest or biggest first.
- **Several at once.** Select files in the bottom strip and delete or keep them together. One Ctrl+Z brings them all back.
- **Themes.** Light, dark or the same as Windows, with six accent colors or your own.
- **Four languages.** English, Turkish, French and Spanish, with more to come. Follows Windows, or choose one in **Settings > Language**.
- **Practice mode.** Try the app on Demo files first. Turn it off in Settings when you no longer need it.
- **Updates itself.** When a new version is out, choose **Update now** or **Update later**. The app downloads it, restarts, and brings you back to the same file.
- **Small.** About 1.9 MB, written in Rust.

<div align="center">
<img src="docs/shot-delete.png" alt="A card dragged to the left with a red Delete label" width="49%">
<img src="docs/shot-keep.png" alt="A card dragged to the right with a green Keep label" width="49%">
</div>

## Download

1. Get [`Tinderust-Setup.exe`](../../releases/latest/download/Tinderust-Setup.exe) and open it.
2. Press **Install**. Tinderust opens, and you can find it in the Start menu from then on.

It installs only for you and needs no administrator rights. To remove it, open **Settings > Apps > Installed apps** in Windows.

Prefer no installation? [`Tinderust.exe`](../../releases/latest/download/Tinderust.exe) runs from any folder and updates itself there.

The files are not code signed, so Windows may show "Windows protected your PC". Choose **More info**, then **Run anyway**.

Made for 64-bit Windows and tested on Windows 11. It needs the Microsoft WebView2 Runtime, which Windows 11 includes.

## How to use

1. Pick a folder on the left. Press **+** to add another one.
2. Swipe left to delete the file, or right to keep it.
3. Press the trash icon at the top to review what you deleted and put files back.
4. Press **Empty Recycle Bin** at the bottom left when you want the space back. It asks first, because this deletes everything in the bin for good, also files you deleted outside Tinderust.

To try it without risk, choose **Demo files** first. They are throwaway files made by the app.

| Key | Action |
| --- | --- |
| <kbd>←</kbd> | Delete (move to the Recycle Bin) |
| <kbd>→</kbd> | Keep |
| <kbd>Ctrl</kbd> + <kbd>Z</kbd> | Undo |
| <kbd>Ctrl</kbd> + <kbd>F</kbd> | Search names |
| <kbd>Ctrl</kbd> + click | Select a file in the strip. <kbd>Shift</kbd> + click selects a range |
| <kbd>Space</kbd> | Play or pause |
| <kbd>↑</kbd> / <kbd>↓</kbd> | Skip 5 seconds forward or back, or scroll a document |
| <kbd>M</kbd> | Sound on or off |
| <kbd>Ctrl</kbd> + <kbd>,</kbd> | Settings |

Holding an arrow key acts on one file only. Files inside subfolders are not shown.

<div align="center">
<img src="docs/shot-video.png" alt="A video playing on the card" width="49%">
<img src="docs/shot-review.png" alt="The list of deleted files, each with a Put back button" width="49%">
</div>

### Kept files

When you open a folder again, files you kept before stay hidden, even after a restart. Press **Show kept before** under the folder name to see them. A file that changed comes up again.

You can turn this off under **Settings > Preferences**. Demo files are never remembered.

### Duplicates

Press **Find duplicates** to compare the files in the open folder. The app compares the whole content, not only names or sizes.

For each group it suggests keeping the file whose name has no "(1)" or "Copy". If that leaves several, it suggests the oldest one. Click a file to change that. At least one copy always stays, and the app checks that this copy is still there before it deletes the others. Files in subfolders are not compared.

<div align="center">
<img src="docs/shot-twins.png" alt="Identical files side by side, each marked Keep or Delete" width="49%">
<img src="docs/shot-select.png" alt="Two files selected in the bottom strip, with Keep and Delete buttons above the card" width="49%">
</div>

### Several files at once

Press **Select**, or hold <kbd>Ctrl</kbd> and click files in the bottom strip. **Select all** takes only the files that match your search and filters. The app asks before it deletes them.

### What you can preview

| Type | What you see |
| --- | --- |
| Photos, videos, sounds | The photo, or a player with a volume slider |
| PDF | Every page, up to 300 |
| Word, OpenDocument text | Text, styles, lists, tables and pictures (`.docx`, `.odt`) |
| PowerPoint | Slides with text, shapes and pictures (`.pptx`) |
| Excel, OpenDocument sheets, CSV | The first 300 rows of each sheet |
| Old Office files, RTF | The text only (`.doc`, `.xls`, `.ppt`, `.rtf`) |
| Text and code | The first 256 KB, even if the file type is unknown |
| E-books | Cover, title and first chapters (`.epub`) |
| Archives | The list of files inside (`.zip`, `.rar`, `.7z`, `.tar` and more) |
| Fonts | A sample in that font |

<div align="center">
<img src="docs/shot-word.png" alt="A Word document open on the card" width="49%">
<img src="docs/shot-slides.png" alt="A PowerPoint slide open on the card" width="49%">
</div>

No other program is needed, and files are only read. Word and PowerPoint previews show the content but may not match the original layout exactly. Charts are left out. Files locked with a password show only their icon.

### Settings

Open **Settings** at the bottom left. Pick a theme and an accent color, choose the language or which file types show a preview, or hide practice mode once you know the app.

Under **Settings > Top bar** you can turn off each button above your files on its own: the file types, search, the quick filters, **Find duplicates** and **Select**. This hides only buttons, never files.

The left column shows the size of everything you have deleted so far. You can turn that off under **Settings > Statistics**.

**Settings > Other apps** shows more apps from Mei, such as [Services Reimagined](https://github.com/leachou0/Services-Reimagined).

<div align="center">
<img src="docs/shot-settings.png" alt="Settings with Light, Dark and Same as Windows themes and a row of accent colors" width="49%">
<img src="docs/shot-light.png" alt="The light theme with a blue accent" width="49%">
<img src="docs/shot-turkish.png" alt="The app in Turkish" width="49%">
<img src="docs/shot-update.png" alt="The update notice in the left column with Update now and Update later" width="49%">
</div>

### Updates

The app asks GitHub for a newer version when it opens, and every six hours while it stays open. **Update later** hides the notice for a day. You can turn this off under **Settings > Preferences**, or check yourself under **Settings > About**.

Every download is compared with the SHA-256 that GitHub lists for it before it replaces anything. After the restart, files you deleted are still in the Recycle Bin, but Ctrl+Z no longer reaches them.

Versions before 0.10.0 cannot update themselves, so download once more if you have one of those.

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

The app has no account and no tracking, and it opens no network port. It goes online only to look for updates on GitHub, and sends nothing about you or your files. It keeps its settings in `%LOCALAPPDATA%\Tinderust`, together with the names of files you kept and the total size of files you deleted. That stays on your computer.

## License

[MIT](LICENSE). The interface font is [Inter](https://rsms.me/inter/), under the [SIL Open Font License](assets/inter-LICENSE.txt).

The look is inspired by the Prism download manager. Tinderust is not affiliated with Tinder, Prism, RustyFiles or Arke.
