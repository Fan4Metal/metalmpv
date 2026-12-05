<p align="center">
  <img src="images/icon.png" width="128" height="128" alt="MetalMPV icon">
</p>

<h1 align="center">MetalMPV</h1>

<p align="center">A fast video player for Windows built on libmpv</p>

<p align="center">
  <a href="https://github.com/Fan4Metal/metalmpv/releases/latest"><img src="https://img.shields.io/github/v/release/Fan4Metal/metalmpv?label=release" alt="Latest release"></a>
  <img src="https://img.shields.io/badge/Windows-10%2B-0078D6" alt="Windows 10 or later">
  <img src="https://img.shields.io/badge/Rust-B7410E?logo=rust&logoColor=white" alt="Rust">
  <a href="#license"><img src="https://img.shields.io/badge/license-MIT%20%2B%20GPL--3.0-blue" alt="MIT license, GPL-3.0 with libmpv"></a>
</p>

<p align="center"><b>English</b> | <a href="README.ru.md">Русский</a></p>

MetalMPV is a video player for Windows with a classic layout: the picture fills the window, the seek bar and the buttons sit under it with Play in the middle, and the playlist opens on the right. Playback is done by [libmpv](https://mpv.io), the library of the mpv player, so practically every video and audio format plays, with hardware decoding where the graphics card supports it. The program is built for opening files quickly and for instant seeking on keyframes.

![MetalMPV's start screen, with the control bar at the bottom](images/screenshot.png)

*Screenshot of version 0.1.0.*

## Features

- **Fast start**: the playback engine starts while the window is being created; on a warm start the first frame of a 1080p file appears about 0.4 s after the program is launched.
- **Instant seeking on keyframes** with the arrow keys, exact seeking and frame stepping on other keys (see [Keyboard shortcuts](#keyboard-shortcuts)); every seek is reported on the screen.
- **Every common format**: MP4, MKV, AVI, MOV, WebM, TS, WMV and more, audio files included, and DVD and Blu-ray folders and images; subtitles next to the video are loaded automatically.
- **Hardware decoding** (NVDEC, D3D11VA and others, chosen by libmpv), which can be turned off in the settings.
- **Picture quality**: fast, standard or high-quality scaling, mpv's user shaders (FSR, Anime4K and the like), smooth motion, frames shown to the screen's refresh rate and blended between them, and colours converted to the monitor's ICC profile (see [Settings](#settings)).
- **Audio tracks and subtitles** in one window by the volume (`T`); sound (a dubbing, for instance) and subtitles from files of their own, also taken from the video's folder (see [Audio and subtitles](#audio-and-subtitles)).
- **Video, sound and subtitles panel** (`U`): the picture's colour, zoom and pan, sharpness, noise reduction, aspect ratio, deinterlacing, HDR tone mapping and rotation; the output device, channels, volume boost up to 200 %, normalization, clearer speech, stereo to 5.1, the subwoofer, a ten-band equalizer and Dolby and DTS sent to a receiver undecoded; the look of the subtitles (see [Video, sound and subtitles panel](#video-sound-and-subtitles-panel)).
- **File information** (`I`): the cover, the tags and the details of every track in a window over the player, or its main facts alone over the picture (`Ctrl+I`); the cover of an audio file fills the picture (see [File information](#file-information)).
- **Video map** (`Ctrl+M`): frames of the whole file in a grid on one picture, put on the clipboard for a chat with a language model; also from the command line (see [Video map](#video-map)).
- **Comparing two videos** (`Ctrl+Shift+O`): two encodes of a video on the same frame, split by a line that follows the mouse, side by side or flipped one for the other, zoomed together (see [Comparing two videos](#comparing-two-videos)).
- **Window for the picture**: 50–200 % of the video's size, the largest window without black bars, fullscreen without black bars, four layouts of the interface, a mini player over the other windows (see [Window size and layouts](#window-size-and-layouts)).
- **Chapters, A-B repeat, bookmarks, going to a time**: see [Chapters](#chapters), [A-B repeat](#a-b-repeat) (also saved as a file of its own), [Bookmarks](#bookmarks) and [Go to time](#go-to-time).
- **Resume**: a film opened again goes on from where it was stopped, with the audio track and subtitles chosen in it (see [Settings](#settings)).
- **Playlist**: files opened together or dropped onto the window, optionally the folder's files or an album's tracks; a search, M3U and IPTV lists with groups and channel logos, lines of how far each file was watched (see [Playlist](#playlist)).
- **One window**: a file opened from Explorer while the player runs is played in the window already open; with **Several copies** on in the settings, each start and each file open a window of their own.
- **File types**: the player can be registered with Windows for its formats, each with an icon of its own (see [File types](#file-types)).
- **English or Russian interface**: it follows the language of Windows and can be changed in the settings (`F5`).
- **Portable**: the [portable archive](#installation) keeps its settings next to the program.
- **Privacy**: no network access beyond the addresses opened, the optional update check and the logos of IPTV channels, which can be turned off (see [Update check and privacy](#update-check-and-privacy)).

## Installation

The installer and the portable archive are on the [Releases](https://github.com/Fan4Metal/metalmpv/releases) page. Both contain `libmpv-2.dll` (about 115 MB unpacked), the playback engine, which must stay next to `metalmpv.exe`. The executables are not code-signed, so Windows SmartScreen may warn about an unknown publisher on first launch.

- **Installer**, `MetalMPV_<version>_Setup.exe`: needs no administrator rights; the program is placed in `%LOCALAPPDATA%\Programs\MetalMPV` and keeps its settings in `%APPDATA%\MetalMPV`. Its **File types** task, on by default, registers the player for its formats (see [File types](#file-types)); on the last page it offers to open Windows Settings to choose the player as the default. Uninstalling removes the registration; the settings (with the remembered positions and the channel logos) are kept.
- **Portable archive**, `MetalMPV_<version>_portable.zip`: the program in a `MetalMPV` folder, run without installation; the settings are kept next to it, so it can be carried on a removable drive.

<details>
<summary>Where the portable program keeps its settings</summary>

The archive holds an empty `metalmpv.ron`. While that file is next to `metalmpv.exe` and the folder is writable, the settings are kept in it. Without the file, the program keeps them in `%APPDATA%\MetalMPV`, as the installed program does. The About window shows where the settings are kept.

Beside the settings file lies a copy of it made at each start (`app.ron.bak` or `metalmpv.ron.bak`); a settings file found damaged, for instance by a power cut while it was being written, is replaced by that copy.

</details>

## Usage

### Opening files

A file is opened with the **Open** button (the eject symbol, `Ctrl+O`), by dropping it onto the window, from Explorer (**Open with**), or from the command line: `metalmpv.exe file.mkv [more files]`. Several files make a playlist; at the end of a file the next one starts. `Ctrl+U` or **Open an address…** in the context menu plays a direct link to a video or a stream. `Ctrl+V` opens the files copied in Explorer, or the addresses and paths on the clipboard. While nothing plays, the start screen lists the files played last.

<details>
<summary>Dropped files, M3U and IPTV lists, DVDs and Blu-rays, addresses, recent files, the taskbar</summary>

- **Dropped files** are added to the end of the playlist, and play at once only when the playlist was empty or nothing plays (a file the playlist has already plays then from its place; added out of sight, the on-screen message says how many). A subtitle or sound file dropped with a video while nothing plays goes with that video.
- **M3U and M3U8 playlists** opened, dropped or given on the command line are replaced by their entries: relative paths are from the playlist's folder, `file:///` addresses are taken as paths, and an `.m3u` file not in UTF-8 is read in the system's code page, as older players wrote it. An HLS stream's playlist, with `#EXT-X-` tags, is played as one stream instead. A playlist at an address (`http://…/list.m3u`) and one listed inside another are replaced too, once mpv has read them. Of a list's addresses, only streams play (http, https, rtsp, rtmp, udp and the like); a list from an address names no files on the computer.
- **IPTV lists**: the `#EXTINF` lines name the entries. The playlist, the window title and saved frames show the channel's name instead of the stream's file name, the tooltip of an entry shows its group, and the channel's logo (`tvg-logo`) is shown beside the name (see **Channel logos** in the settings); **Save the list** writes the names, logos and groups back.
- **DVDs and Blu-rays**: a folder holding `VIDEO_TS` or `BDMV` (a disc copied to the computer, or a drive's root), or that folder itself, opened, dropped or given on the command line plays as the disc: a DVD opened from its start begins with what the disc plays first and then its menu (see [DVD menus](#dvd-menus)), a DVD with a remembered position and a Blu-ray with the longest title (the others are in the **Titles** submenu, see [Titles of a disc](#titles-of-a-disc)), with its chapters, audio tracks and subtitles, as one entry named after the folder. `VIDEO_TS.IFO` and `index.bdmv` can also be chosen in the Open dialog. An image of a DVD or Blu-ray (`.iso`, or `.img` as other programs name the same copy) plays the same way, without mounting it; a folder's images are listed with its files when they hold a DVD or a Blu-ray (the start of each image is read to tell), so a folder of a set's discs makes a playlist. A Blu-ray's menus are not shown, and a copy-protected disc may not play (the keys of a Blu-ray's AACS are not supplied).
- **Addresses**: a direct link to a video or a stream (http, https, rtsp, rtmp, udp and others; an address on the command line works too). While an address opens, the window shows "Connecting to …" and **Stop** cancels the attempt; an address that has not opened within 20 seconds is stopped and counts as one that cannot be played, so a playlist moves on to its next entry. Pages of YouTube and other sites are not supported, since the player does not use yt-dlp.
- **Recent files**: the start screen lists the files played last under the RECENT heading, centred under the hint (up to eight, as many as the window's height allows; the rest of the thirty kept scroll in their place). A click plays one, and **Clear the list** empties it, as does **Forget all** under Resume in the settings. With **Remember the recent files** off, no files are kept.
- **The playlist between runs**: with **Restore the playlist** on (the default), a start without files shows the playlist of the last run, IPTV names and groups included, with the entry that played as the current one; **Play** goes on with it from where it was left. Files opened at the start replace it.
- **Taskbar**: the program's button shows the position as its progress (yellow while paused), and its thumbnail has the buttons **Previous file**, **Play**/**Pause** and **Next file**.
- **Sleep**: while a video plays, the display does not turn off and the computer does not sleep; while only sound plays, the computer does not sleep, and when playback pauses or ends, Windows' power settings apply again.
- **After playback and sleep timer**: after the file or the playlist the player closes, the computer sleeps or shuts down, or playback pauses after a set time (see [After playback](#after-playback)).

</details>

### Window and fullscreen

The window has its own title row: it is moved by dragging the title, the picture or the free space of the control bar, resized by its edges, and maximised by a double click on the title. A double click on the picture or `Enter` switches to fullscreen, where only the picture is left; the control bar at the bottom and the file's name at the top appear over it independently, each while the pointer is near its edge, and the pointer itself hides after half a second of rest away from them. The strip with the name can be turned off, and the transparency of both is set in the settings. `L` or a middle click shows the playlist over the right side of the screen, as tall as it and resized by its left edge; `Esc` or the same key hides it, and leaving fullscreen does so too.

The control bar holds the seek bar (a click or a drag moves there; the time under the pointer is shown, with the frame near it for a file on the computer), the time (a click on it switches between the position with the duration, the position alone and the time remaining; the choice is kept), the buttons **Open**, **Stop**, **Previous file**, **Play/Pause**, **Next file**, **Settings** and **Playlist**, the Video, sound and subtitles panel and the tracks buttons, the sound on/off button with the volume, and the fullscreen button. A right click on the picture opens a menu with the same commands.

### Window size and layouts

`1`–`4` size the window for 50 %, 100 %, 150 % or 200 % of the video, `5` makes the largest window without black bars, `` ` `` (the key left of `1`) fits the window to the picture, and `6` switches to fullscreen with the picture cropped to fill the screen. `8` switches between four layouts of the interface, `7` leaves only the picture, and `0` makes the window a mini player. The same commands are in the **Zoom** and **View** submenus of the picture's context menu.

<details>
<summary>More on the window's size and the layouts</summary>

- **Window for the picture**: at 100 % a pixel of the video falls on a pixel of the screen. `5` makes the largest window the screen holds with the picture's shape, and `` ` `` fits the window to the picture shown, removing the black bars. A maximised window is restored first and fullscreen is left; a window that would not fit the screen is made smaller, the picture keeping its shape, and keeps its centre where possible.
- **Fullscreen without black bars**: `6` enlarges the picture to fill the screen, its edges cropped; `6` again shows the picture whole with the black bars, still in fullscreen, and leaving fullscreen does so too.
- **Layouts**: **Full** (the title row and the control bar of two rows), **Without the title row**, **Compact** (no title row, the control bar in one row: Play, previous and next, the time and the seek bar from the left, the volume and the other buttons on the right; Open and Stop remain in the context menu and on the keys, and in a narrow window the less needed buttons are left out so that the seek bar keeps its room) and **Only the picture**. Without the title row, the title row with the window's buttons appears over the top of the picture while the pointer is there. The layout is kept between starts (also chosen on the General page of the settings); in fullscreen the control bar is compact in the compact layout. On a change of layout the window grows or shrinks by the difference, so the picture keeps its place and size; a maximised window or one in fullscreen keeps its size and is fitted once restored.
- **Only the picture** (`7`) hides the title row, the control bar and the playlist. The title row appears over the picture's top and the control bar of the layout chosen over its bottom while the pointer is near the edge, and the window is still moved by dragging the picture and resized by its edges. `7` again, `Esc` or **Show the interface** at the top of the context menu brings back the layout shown before (the full one after a start with only the picture); so does asking for the playlist (`L`, the middle click, the context menu), which then shows it.
- **Mini player** (`0`, the button left of Minimize in the title row, or **View → Mini player** in the context menu): the window becomes small and stays over the other windows, showing only the picture; the first time it is 384 points wide in the bottom right corner of the screen, later where it was left and of the size it had. Its shape follows the picture's, also while its edges are dragged and when another file is opened, and while it is moved it is drawn to the edges and corners of the screen. While the pointer moves over the picture, or nothing plays, Play, the sound and the volume and the seek bar appear at the bottom, and the button back to the player's window in the top right corner. The picture moves the window, the wheel sets the volume and the keys work as usual. `0` again, a double click on the picture, the button or **The player's window** at the top of the context menu bring back what was before it: the window as it was, maximised if it was, or fullscreen; `Esc` brings the window back; so do the playlist, fullscreen, the window sizes, the layouts, the tracks window, the panel and the file information.

</details>

### Playlist

The playlist (`L`) lists the files with the current one highlighted. A double click plays an entry, the selected entries are moved by dragging them, and the right button opens an entry's menu. The icon buttons above the list add, remove, sort, clear, save and shuffle the entries and switch the repeat mode; their names are shown in the tooltips. The magnifier or `Ctrl+F` searches the list.

<details>
<summary>Selection, menus, progress lines, groups, search, buttons, repeat</summary>

- **Selection**: a click selects an entry, `Ctrl`+click adds one to the selection or takes it out, `Shift`+click selects a range of the entries shown (a search or a folded group leaves the others out of the selection, as does **Select all**). The list scrolls to the current entry when it changes.
- **Moving**: the selected entries are moved by dragging them; a line shows where they go (not while searching or in groups).
- **Entry's menu**: **Play**, **Show in its folder**, **Copy the path** (the paths of all the selected entries), **Select all** and **Remove from the list**.
- **How far files were watched**: under an entry a thin line shows how far it was watched, and a tick at the right marks a file watched to its end (for files of five minutes or more, while **Go on from where it stopped** is on). **Show how far files went** in an entry's menu turns the lines off and on (the ticks stay), and the choice is kept.
- **IPTV groups**: the entries of an IPTV list with groups (`group-title`) are shown under their groups, which fold by a click on their headers; a group's menu folds or unfolds them all, and **Show the groups** in the menu of an entry or of a group turns them off and on, and the choice is kept.
- **Search**: the magnifier at the right of the buttons, or `Ctrl+F`, shows a search field. The list then shows the entries whose names contain the text typed, `Enter` plays the first one, and `Esc` in the field closes it; outside the field `Esc` does what it always does.
- **Buttons**: add files (**+**), remove the selected entries (**−**, `Delete`), sort the list by name, numbers by value (the bars with an arrow), clear it (the bin), save it as an M3U8 playlist (the arrow into a tray), and after a line, shuffle it (crossing arrows; the current file plays on, first in the list).
- **Repeat**: the loop button, `R` or the **Repeat** submenu of the context menu switches the repeat mode, which is kept: off, the file (played again without a gap) or the list (the first file after the last; **Next** and **Previous** go round).

</details>

<details>
<summary>The playlist in a window of its own</summary>

The button at the right end of the playlist's buttons (a window with an arrow), or **View → Playlist in a window of its own** in the picture's context menu, moves the list into a window of its own and back. That window is frameless as the player's, with a title row of its own (dragged to move the window, a close button on the right) and edges that resize it; it has no taskbar button, stays above the player and is minimised with it; the first time it stands at the player's right edge, as tall as the player.

Moved near an edge of the player, it is drawn to it and lined up with the player's top, bottom or side; once it touches an edge, it goes along when the player is moved or resized (not while the player is maximised or in fullscreen). In fullscreen it is hidden while it would cover the player's screen. The player's keys work in it, except `Esc`, which closes it. Its place and size are remembered.

</details>

### Video, sound and subtitles panel

`U` (also `F7`), the sliders button left of the tracks button in the control bar, or **Video, sound and subtitles…** in the picture's context menu opens a panel over that button with the tabs **Video**, **Sound** and **Subtitles**. Playback and the keys go on while it is open; a click outside it, the button again, `U`, `F7` or `Esc` closes it. The camera in its head, **Save the frame** (`Ctrl+E`), saves the frame on screen.

<details>
<summary>How the panel works</summary>

- **Place**: over its button, as the tracks window is (at the bottom right corner when only the picture is shown), as tall as its tallest tab, whichever is shown; in a window too low for it, it takes the height there is above the button and its tabs scroll under the head.
- **Sections**: in the tabs, a click on a section's title folds the section or unfolds it, and the panel keeps that between runs.
- **Values** are set by sliders whose rail is lit from the starting point to the knob, so that a change shows at once; the arrows at the slider's ends move the value a step back or forward, again and again while held; the value beside each can also be dragged or typed and is shown in the accent colour while it differs from the default, which a double click on the slider or the round arrow beside it brings back. On and off are switches.
- **Tooltips**: each setting's tooltip says how it applies: to which subtitles, on the processor or the graphics card, whether it is kept between runs.
- **Save the frame** saves the frame as decoded, without subtitles, as a PNG or a JPG (see Video in the settings) named after the file and the position into `Pictures\MetalMPV` or the folder chosen; a right click on the camera offers **Open the folder**.

</details>

<details>
<summary>Video tab</summary>

- **Colour**: the brightness, the contrast, the saturation, the hue and the gamma, from −100 to 100.
- **Zoom**, from 50 to 1600 % (the slider goes to 400 %, the field and the arrows further), and under it the navigator: the picture in small with the part on screen framed. The frame is dragged, or put where a click lands, to pan the picture (up to ±50 % of it either way); the figures beside **Pan** take it typed, and a double click on the navigator centres it. **Navigator on the picture** shows the same in the picture's bottom right corner while it is zoomed in past the window (above where the control bar comes over the picture).
- **Sharpness** (AMD's contrast adaptive sharpening) and **noise reduction** (from 0, off, to 100 %; 40 % is FFmpeg's usual strength, more blurs). **Gradient smoothing** removes the steps in skies and dark scenes.
- **Aspect ratio**: the file's or one forced on it: 4:3, 16:9, 16:10, 1.85:1, 2.35:1 or 2.39:1 (also in the **Aspect ratio** submenu of the picture's context menu).
- **Deinterlacing** weaves interlaced pictures, as in TV recordings, into whole frames: automatically for frames marked interlaced (the default), always or never.
- **HDR on SDR** chooses how an HDR picture is brought down to an ordinary screen: automatically (the list names the curve it takes, BT.2390), BT.2390 (the standard's), Hable (filmic), Möbius (bright), Reinhard (soft) or clipped; **Off** shows the signal as it is, unconverted (washed out on an ordinary screen, for comparison), and leaves files that are not HDR alone.
- **Rotation and flips**: **Rotation** chooses the angle, 0°, 90°, 180° or 270° clockwise (`Ctrl+R` turns it on by 90°), and **Flip** turns the picture upside down or mirrors it, each lit while on.

The sharpness, the noise reduction and the flips are FFmpeg filters run by the processor (while any of them is on, hardware decoding copies each frame back to memory for them); the rest is done by the graphics card. The adjustments apply to every file until the program is closed, and between runs with **Remember** on; **Reset all** puts them back.

</details>

<details>
<summary>Sound tab</summary>

The tab (also opened by the Equalizer action, which has no default key) starts with what is playing: the track's channels drawn as speakers round the listener (and, when the sound is mixed to other channels for the device, an arrow to the device's), its format as the decoder names it (E-AC3 Atmos, DTS-HD MA and the like; the codec's full name in the tooltip), its channels, sampling rate and bitrate of the moment, and what the device receives (the rate, the channels and the sample format, or the bitstream passed to a receiver). Then it holds:

- **Output device**: while the chosen one is unplugged, the sound goes to Windows' default.
- **Channels**: Auto follows the device's setup in Windows; mono, stereo, 5.1 or 7.1 mixes the sound to that layout.
- **Receiver**: Dolby and DTS sound sent out compressed for a receiver to decode (over S/PDIF AC3 and DTS, over HDMI also E-AC3, DTS-HD and TrueHD). The player's volume, normalization, equalizer and channels do not apply to it, Windows gives the device to the player alone, and a format the device does not take is decoded as usual.
- **Volume boost**: up to 130, 150 or 200 %; loud passages may then distort.
- **Delay** of the sound against the picture: a slider of ±5 s; the keys go further, and it is not kept between runs.
- **Normalization** (FFmpeg's `dynaudnorm`): quiet dialogue louder, loud scenes quieter; its **Strength** soft, medium or strong raises quiet passages up to 3, 5 or 10 times, the strong following the quickest.
- **Clearer speech** raises the voice over the music: in a stereo track through FFmpeg's dialogue enhancer, in a 5.1 or larger one by raising the centre channel, a mono one as it is. Its **Strength**, +1 to +20 dB (+4 by default), is how much louder the voice is than the rest: the centre is raised up to 12 dB, past that the other channels are lowered instead, so that a loud voice does not distort; in stereo the enhancer works as strongly first (up to its limit at 12 dB).
- **Stereo to 5.1** spreads a stereo track over 5.1 for speakers that take it (FFmpeg's `surround`: what both sides share, mostly the voice, goes to the centre, what differs to the surrounds, the low end to the subwoofer; Clearer speech then raises that centre); not while Channels makes the sound mono or stereo. Under it, **Subwoofer up to** sets where the subwoofer's sound ends (40–200 Hz, 80 by default, the cinemas' crossover; it fades out up to twice that), and **Bass to the subwoofer only** takes the low end out of the other speakers instead of only copying it to the subwoofer, for small front speakers.
- **Subwoofer**: its **Level** in dB (−20 to +10), for a 5.1 or 7.1 track against the track's own level, for Stereo to 5.1 against a 5.1's standard, 10 dB under the other channels, as receivers play that channel 10 dB louder; and **Cut the infrasound**, which takes out what lies under the frequency set (15–40 Hz, 25 by default; 24 dB an octave) in all channels: a subwoofer hardly plays it, but its cone is driven to the limit and the bass bubbles, and films with deep bass hold much of it.
- **Equalizer**: ten bands, 31 Hz to 16 kHz, ±12 dB a band (a double click or the round arrow under a band puts it back to 0), with a scale of ±12 dB, the 0 dB line and a curve through the bands. Its switch turns it on, and the list beside it holds the presets Flat, Rock, Pop, Jazz, Classical, Bass, Voice and Treble. The plus beside the list saves the gains under a name typed in the row that appears (Enter saves, Esc gives up; a name already there is replaced); such gains follow the presets in the list under "Mine", at most twenty, and the bin deletes the ones chosen.

A function's settings show only while it is on. **Reset all** puts the rest back, the delay included; the output device, the receiver and one's own equalizer gains stay. All but the delay are kept between runs; the equalizer, the normalization and clearer speech do not apply to sound sent to a receiver undecoded.

</details>

<details>
<summary>Subtitles tab</summary>

- **Looks**: ready-made ones first: soft with a shadow (the default), classic as in mpv, thin outline, bold with a thick outline, shadow only, cream, pale mint, on a dark box, and dark on a light box. Each sets the colours, the outline, the shadow, boldness and the box, and leaves the font, the size and the height as they are (the list says "Custom" once anything of it is changed).
- **One's own looks**: the plus beside the list saves the whole look, the font, the size and the height included, under a name typed in the row that appears; such looks follow the ready-made ones under "Mine", at most twenty, and the bin deletes the one chosen. They are kept between runs, and Reset in the settings keeps them.
- **Sample**: under the list, large sample text shows the look roughly, in the interface's font and at a fixed size, on a ground from dark to light.
- **Settings**: the font and the size (of all subtitles, ASS included), bold letters, the colour of the letters and of their outline, the outline's thickness, the shadow, a slightly see-through box behind each line in place of the outline (of the outline's colour, the thickness becoming its margin), and the height of the subtitles on the picture.
- **In the black bars** (on by default): where the picture has black bars, subtitles, ASS ones too, go in them; off, over the picture.
- **Style for ASS too**: the font, the colours and the outline replace those of ASS subtitles as well, whose signs and effects then lose their look.
- **Delay**: a slider of ±5 s, not kept between runs. Under it a timeline shows a stretch of time round the position, the vertical line in the middle, with the lines of a subtitle file of its own (SRT, WebVTT, ASS) as blocks moved by the delay. Dragging the blocks sets the delay, and a line's start stops for a moment on the position line; so a pause where a line is spoken and its block put on the line match the subtitles to the speech. The arrow buttons at its ends put the line before or after the one on screen at the position (`Ctrl+Shift+←` and `Ctrl+Shift+→`, for any subtitles), and − and + widen or narrow the stretch, from 10 s to 5 min 20 s.

**Reset all** puts the look, the place and the delay back. Without **Style for ASS too**, the size and the height apply to all subtitles, the font and the colours to text subtitles (SRT and the like). All but the delay are kept between runs.

</details>

### Audio and subtitles

The button with a speech bubble left of the volume (`T`) opens a window with the audio tracks and the subtitles of the file. Each entry names the language first and the track's title after a dash ("Russian — Superbit"), with badges for the format, the channels and whether the track is external, forced or the file's default. A choice applies at once and the window stays open. The **+** at the right of the **Subtitles** heading adds subtitles from a file of their own (SRT, ASS, SSA, VobSub, PGS, WebVTT); a subtitle file dropped onto the playing video is added the same way, and subtitles named like the video next to it are loaded by themselves. The **+** of the **Audio** heading likewise adds an audio track from a file of its own (MKA, AC3, E-AC3, DTS, TrueHD, AAC, MP3, FLAC and others), such as a dubbing, and plays it. The same is in the context menu's **Audio** and **Subtitles** submenus as **Load from a file…**. A track added from a file of its own, by hand or by itself, has a cross at the right of its row while the pointer is over it: the cross takes the track away, and the file's own sound plays in place of a sound taken away.

Second subtitles are shown at the top of the picture together with the usual ones at the bottom, for instance a translation over the original. The button with a screen and a line at its top, at the right of a subtitle row in the tracks window while the pointer is over it, shows them or takes them away; the subtitles shown there are marked **at the top** and the button stays filled; they are also chosen in the **Second subtitles** submenu inside **Subtitles** of the picture's context menu and in turn with `Shift+S`. The subtitles shown at the bottom cannot be the second ones as well: choosing them there takes the second ones away. Their position follows the subtitles' one, mirrored from the top.

<details>
<summary>Sound from files of their own</summary>

- **Beside the video**: sound files whose names hold the video's (`Film.mka`, `Film.RUS.ac3`) are loaded with it from its folder and from an `Audio`, `Sound`, `Sounds`, `Rus Sound`, `Audio Rus` or `Звук` folder beside it (the **Sound: load from the folder** setting on the **Tracks** page). Such a track plays first. Its language is taken from the file's name (`RUS` in `Film.RUS.ac3`). Nothing is loaded for sound files themselves, such as an album's tracks.
- **Dropping**: sound files dragged over a playing video offer two places: the left one adds them to the playlist, the right one (**Drop to add the sound to**) loads them as audio tracks of the video.
- **Remembering**: an audio track of a file of its own, once chosen, is remembered by that file, as subtitles are, and loaded again when the video is opened again; a file no longer there leaves the track the file itself chooses.
- **Saving the A-B stretch** takes the sound from the same file.

</details>

<details>
<summary>More on the tracks window</summary>

The two lists are shown as tabs; the button at the right of the tabs shows them side by side in two columns instead, and the same button in that view turns back to tabs (the choice is kept between runs). A long list scrolls. As with the Video, sound and subtitles panel, which it replaces at that place, playback and the keys go on while it is open, and a click outside, the button again, `T` or `Esc` closes it. The same lists are in the picture's context menu, and every change is reported on the screen.

</details>

### Chapters

When the file has chapters, the seek bar is cut at the start of each, and the tooltip over the bar names the chapter under the pointer. The marks are turned off and on in the **Chapters** submenu of the picture's context menu or in the settings (**Playback**). Under the playlist, the **Chapters** section lists them with their starts, the playing one highlighted; a click goes to a chapter, and a click on the header folds the section. The same list is in the **Chapters** submenu. The move is reported on the screen with the chapter's number and title.

### Titles of a disc

A DVD or Blu-ray holds several titles: the film, films about its making, trailers, extras. Without the menu, the longest title plays first; the **Titles** submenu of the picture's context menu lists the disc's titles by their numbers and lengths as the disc gives them, the playing one marked, leaving out those under 10 seconds (logos and pieces of the disc's menus). A click plays a title from its start, with its own chapters and duration, and the screen names it. The position of a disc is remembered in its longest title only, and a disc opened again with a position goes on in that title. A Matroska file with several editions lists them the same way, in the **Editions** submenu.

### DVD menus

A DVD opened from its start shows what the disc plays first (warnings, logos) and then its menu, as a DVD player does. While a menu is on the screen, the arrow keys move between its buttons, `Enter` presses the highlighted one and `Backspace` goes back to the previous menu; the pointer over the picture highlights the button under it, and a click presses it (a double click still switches fullscreen). Outside a menu these keys keep their own commands. `Alt+M` or **DVD menu** in the picture's context menu goes to the disc's menu from the film. A title started from the menu plays with its own chapters and duration; when it ends, the disc goes on as it was made to, usually back to its menu, so the playlist does not move on. A remote's buttons that a disc's screens name are these keys: `>>|` and `|<<` are `Ctrl+PageDown` and `Ctrl+PageUp` (the next and previous chapter: in a still gallery each picture is one; in a menu its next and previous part, so that "press >>| to continue" goes on), `MENU` is `Alt+M`. A still picture that waits for a key holds as on a player, instead of being taken for the end of the file. The buttons are drawn by the disc's subpicture stream, which is shown during a menu even when the subtitles are off. The position is remembered while the longest title plays, not in a menu; a DVD with a remembered position opens in that title, without the menu.

### Go to time

`Ctrl+G` or **Go to time…** in the picture's context menu opens a window with the position playing in its field, selected, so that a time typed replaces it. The field takes `1:23:45`, `83:20`, a number of seconds (`5000`), a fraction after a point or a comma (`1:23,5`), a share of the file (`50%`), or a move from the position playing (`+30`, `-1:00`, `+10%`); under the field the window shows the time this names, with its share of the file, or says that the text is not a time in this file. `Enter` or **Go** moves there to the exact frame; a time past the end goes to the end.

`Ctrl+Shift+C` puts the position playing on the clipboard as text, as the bar shows it (`23:45`, or `1:23:45` in a file of an hour or more), to refer to a moment; the OSD says so. The **Copy the time** submenu of the picture's context menu, and the context menu of the time in the control bar, offer both forms, each item named by the time it copies: that one and the time to the millisecond, `00:23:45.678`, the form converters and editors take (ffmpeg, mkvmerge, subtitle editors; a point whatever the language). The second has no key at first; one can be given in the settings. Either time can be pasted into this window.

### After playback

The **After playback** submenu of the picture's context menu chooses what is done when playback ends: nothing (the default), stop playing (the next file does not start), close the player, put the computer to sleep, or shut it down; and when: after this file, or after the playlist (its last entry; the repeat of the list or of the file is set aside meanwhile). The choice is done once and is not kept between runs. Before the player closes or the computer sleeps or shuts down, a window counts down (10 s to close, 30 s to sleep or shut down) with **Cancel** (also `Esc`) and a button that does it at once; a minimised window is restored for it. The player saves its settings and positions first; programs with unsaved work may still hold a shutdown up.

The **Sleep timer** submenu pauses playback after 15, 30, 45, 60, 90 or 120 minutes; the sound fades out over the last 30 seconds, and after the pause the volume is as it was. When **After playback** names closing, sleep or shutdown, it follows that pause instead of waiting for the end. The submenu's title shows the minutes left; a key of one's own goes through the lengths and off.

### Bookmarks

`Ctrl+B` or **Bookmarks → Add a bookmark here** in the picture's context menu keeps the file playing and the position. The **Bookmarks** submenu lists them, the latest first, each by the file's name and the time with a thin line under it showing where in the file it is, those of the file playing marked: a click goes there, in the file playing at once, else playing its file from that place (its playlist entry, or the file opened); the cross beside one deletes it, and **Delete all bookmarks** deletes them all. Up to 30 are kept between runs, the oldest giving way; Reset in the settings keeps them.

### A-B repeat

`[` marks the start of a stretch at the position playing and `]` its end; from then on, playback goes back to the start each time it reaches the end, until `\` turns the repeat off. An end marked without a start repeats from the beginning of the file, and an end before the start swaps the two. The points appear as yellow ticks on the seek bar with the stretch between them highlighted, the on-screen message gives them to a tenth of a second, and the **A-B repeat** part of the **Repeat** submenu of the picture's context menu does the same. The points belong to the file: another file starts without them.

`Ctrl+Shift+S` or **Save the stretch…** in the same submenu saves the stretch between the points as a file of its own, while playback goes on.

<details>
<summary>Saving the stretch as a file</summary>

- **File**: an MP4 next to the source, or in the folder of saved frames for an address, with the times in its name; **…** chooses another. A name typed without a folder goes to that folder, and one without `.mp4`, `.mkv` or `.mov` gets `.mp4`. The file playing and a file already there are not written over, except one the **…** dialog was told to replace; that one is replaced only once the new file is complete.
- **Encoding**: H.264 or HEVC, on the processor (x264, x265) or an NVIDIA card (NVENC), the quality (22 at first; lower is better and larger), and, if wanted, the subtitles shown burnt into the picture in their look. The sound is the audio track playing (one from a file of its own too), in AAC; the audio and subtitle delays and the deinterlacing are those of the player. The stretch is cut exactly at the points.
- **Progress**: a progress bar, **Cancel** and **Hide** follow. Hidden, the window lets the player be used while the saving goes on, and `Ctrl+Shift+S` shows it again; the on-screen message names the file saved, or says why it was not (NVENC needs an NVIDIA card). The choices are kept.

</details>

### Video map

`Ctrl+M` or **Frame → Save a video map** in the picture's context menu saves a video map of the file playing: frames taken at equal steps through the whole file (16 at first, 4 × 4), in a grid on one picture, each with its time in its corner, under a line with the file's name, duration, picture size, codec, frame rate and file size. Such a picture shows a language model (or a person) what the video holds at a glance, with the times to ask about. The frames are taken by a second engine without a window while playback goes on (about 2 s for 16 frames), and the on-screen message counts them; the map is written as a JPG into the folder of saved frames as `<file> map.jpg` and, unless turned off, also put on the clipboard, ready to be pasted into a chat. The frames show the picture as the player does: turned, of the aspect ratio chosen, deinterlaced and mirrored as set on the panel. An upright video gets twice the columns and half the rows, so that the picture stays wider than it is tall. The grid, the width (1536 pixels at first, about the most a model takes in whole), the format and the line on top are chosen under **Video map** on the Video page of the settings.

The same from the command line, without the window, for scripts and agents: `metalmpv.exe --map video.mkv [more videos] [-o FILE|FOLDER] [--grid 4x4] [--width 1536] [--png|--jpg] [--no-info]` writes each map next to its video (an address's into the current folder), or as `-o` says: a path ending in `.jpg` or `.png` names the picture (of one video), any other a folder. The grid takes 2 to 8 columns and 1 to 10 rows, the width 640 to 7680 pixels. The pictures' paths are printed one a line; the exit code is 0, 1 when a map failed and 2 for arguments not understood. The program is a windowed one, so cmd and PowerShell do not wait for it when it is typed at their prompt (its output comes after the next prompt, and its exit code is not seen); scripts, `start /wait` and output sent into a pipe or a file wait for it.

### Comparing two videos

Two versions of a video (two encodes, a source and its copy, a picture before and after a filter) are compared on the same frame, as in video-compare. `Ctrl+Shift+O` or **Compare → Compare with another video…** in the picture's context menu chooses the file (B) to compare the one playing (A) with; in the playlist's menu, **Compare with the current one** pairs an entry with the current one and **Compare the two selected** pairs two selected entries. A video file dragged over the picture while another plays offers two places to drop it: the left one adds it to the playlist, the right one (**Drop to compare with**) compares it with the one playing. From the command line: `metalmpv.exe --compare A B [--offset SECONDS]`.

- **Split line** (at first): one picture, A left of a line that follows the mouse pointer, B right of it. **Side by side**: each whole, side by side or one over the other, whichever shows them larger. **Flip**: one of them whole, `G` shows the other in its place at once, so that the eye catches what changes (the name of the one shown is bright in its corner, the other's dimmed). `K` goes round the three; `G` in another way of showing goes into the flip with B.
- **The same frame**: B is played by a second engine without sound and follows A. Paused, after a seek or a frame step (`,` and `.`), B is put on A's frame exactly; while playing, B's speed is adjusted a little to keep it in step, within a frame of B's. B with another frame rate shows its frame of that moment.
- **The same place**: B is drawn in A's shape and size, with A's zoom, position, turn, colour and filters, so the two pictures meet at the line pixel for pixel. The mouse wheel over the picture zooms in and out about the point under the pointer (up to 1600 %), and the middle mouse button held down drags the zoomed picture; the volume stays on the arrow keys and the control bar, the playlist on `L`.
- **A shift**: `Alt+.` and `Alt+,` move B a frame forward or back against A (`Ctrl+Alt` ten frames), `Alt+0` takes the shift away; the shift is shown in B's corner in frames and seconds.
- `W` swaps the sides. The names of A and B are shown in the bottom corners, with B's state (loading, ended, its shift).
- **The bar over the picture** comes while the mouse moves over it: the ways of showing, the sides swapped (in the flip, the letter of the one shown, which a click flips), B's shift (the arrows a frame each, a click on the figure takes the shift away), the zoom (a click on its figure goes back to 100 % in the middle) and the end of the comparison.
- **The file information** (`I`) while comparing has three tabs: **A and B**, the two files side by side row by row (the file, the playback with each one's bitrate over the last minute, the picture's track, the sound's, the tags), the values that differ bright and those alike dimmed; **A** and **B**, each file's whole information. **Copy all** on the first tab copies both in columns. The chips over the picture (`Ctrl+I`) are shown for each video on its own side.
- The comparison ends with **End the comparison** in the menu, `Esc` (after fullscreen), another file played, Stop or the mini player; the zoom and the position are then put back as they were before it.

### File information

`I`, the **i** button in the title row or **File information** in the picture's context menu opens a window over the player; playback and the keys go on while it is open, and `I` or `Esc` closes it. At the top it shows the cover with the title, the artist and the album, and under them the main facts in rows of chips: the file, the picture and the sound, a chip per audio track (a click on one plays that track), and the subtitles. Below come sections with every detail of the file, the playback and the tracks.

`Ctrl+I` or **Information over the picture** in the context menu shows the same chips alone, see-through, in the picture's top right corner, until `Ctrl+I` hides them (while two videos are compared, each one's chips in the top corner of its own side); they make way for the window while it is open and are not shown in the mini player. They stay on between runs; the **Video** page of the settings turns them on and off, sets how transparent their ground is and, with **In brief**, leaves one row of what plays: the format, the picture's codec, size and HDR, the audio track and the subtitles.

<details>
<summary>What the window shows</summary>

- **Cover**: a click on it shows it as big as the window allows. A channel of an IPTV list is shown by the list's name and group, with its logo in place of the cover once fetched.
- **Chips**: the file (format, size, duration, overall bitrate), the picture (codec, size, aspect ratio, frame rate, bit depth, HDR, bitrate) and the sound, a chip per audio track (codec, channels, language) with the playing one outlined; with more than four, the others are folded into one chip that lists them in its tooltip and shows them all when clicked (the chip **−** after them folds them again, as does another file). The subtitles' chip, on a row of its own, gives their language and count; with more than one track a click shows a chip per track instead, a click on one shows those subtitles, and **−** folds them again. Each chip's tooltip says more: the container's name, the codec's full name and profile, the track's name and details. The chips are coloured: the format in the colours of its file icon, the picture, the sound and the subtitles each in a hue of their own.
- **Sections** fold with a click on their heading and are copied as text from its context menu:
  - **File**: name, folder, size, container, duration, overall bitrate, number of chapters, the program that wrote a Matroska file and when, and the file's dates; a click on the folder shows the file in Explorer.
  - **Playback**, refreshed every second: the bitrates of the moment with a line of the last minute's, the frame rate shown against the screen's, the dropped frames, what the sound device receives (the format passed through, if any) and, for a stream, the data read ahead.
  - **Tags**: the common ones first, named in the interface's language, then the others as the file names them; a long one is cut short, with **more** to show it all.
  - **Tracks**, grouped as video, audio and subtitles, the playing one marked with a dot, each with a line of its format, size, frame rate, bit depth, HDR, channels, sampling rate and bitrate; a sound track's format is named precisely once the decoder reports it (DTS-HD MA, DTS:X, E-AC3 Atmos, TrueHD Atmos, HE-AAC). The pictures stored in the file (a cover, often also its small copy, `small_cover.jpg`) are listed with the video, in a Matroska file each by its name, and a click on one shows it as big as the window allows. A click on a track unfolds its details, and the video on screen is unfolded from the start: the codec's profile and level, the aspect ratio, the channel layout, the bitrate and the stream's size (from the statistics mkvmerge writes into a Matroska file, else estimated), the number of frames, the track's flags and tags, and for the video on screen also the chroma subsampling, the scan, the colour range, primaries, transfer and matrix, the HDR format and light levels with the mastering display, and whether it is decoded in hardware.
- **Copying**: every value can be selected, and its context menu copies it or its row. Two icon buttons at the right end of the title's line, named in their tooltips, act on it: **Copy all** (two sheets) puts the whole of it on the clipboard as text, the values in a column, and shows a tick for a moment, and **Save the cover…** (an arrow into a tray) saves the picture as it is stored.
- **Place**: the window stays at the player's top right corner, also when the player's window is resized. Its bottom edge can be dragged to make it taller or shorter.

</details>

The cover is taken from the file's tags (MP3, FLAC, OGG, Opus, M4A, MP4, WAV, APE and others) or from its attachments (MKV, MKA, WebM); for an audio file without one, a picture named `cover`, `folder` or `front` next to it is used. While an audio file plays, its cover fills the picture with the title, the artist and the album under it.

### File types

The **File types** page of the settings (`F5`) registers the player for its formats, opens Windows' choice of the default program and removes the registration. The registration is per user and needs no administrator rights; the installer registers the formats too. Each format gets a type of its own with an icon (one hue per family of formats, Play on video, a note on audio, a list on playlists).

![The icons of the registered file types](images/file_types.png)

<details>
<summary>The page, the registration and the formats</summary>

- **The page** shows whether the player is registered, a row per action with its button on the right — **Register** (**Update** once registered), **Choose…** for the default program and **Unregister** — and the formats the player registers with their extensions and whether the player opens each by default: the extensions it opens are bright, and a format it opens only some extensions of shows how many. **Choose…** is available once the player is registered.
- **The registration** gives each format a name in Explorer's Type column; the player appears in **Open with** for these files and in **Settings → Apps → Default apps**. Windows lets only the user choose the default program: **Choose…** opens that page of Settings, and Windows also offers the player the next time such a file is opened. A format no program opens yet gets the player as its default at once. **Unregister** removes everything the registration wrote; the choice of another program stays as it is.
- **Registered formats**: video MP4 (`.mp4`, `.m4v`), MKV, WebM, AVI (`.avi`, `.divx`), MOV (`.mov`, `.qt`), WMV (`.wmv`, `.asf`), FLV (`.flv`, `.f4v`), MPEG (`.mpg`, `.mpeg`, `.m2v`, `.vob`), TS (`.ts`, `.m2ts`, `.mts`), 3GP (`.3gp`, `.3g2`), OGV and RM (`.rm`, `.rmvb`); audio MP3, FLAC, AAC (`.m4a`, `.aac`), Ogg (`.ogg`, `.oga`), Opus, WAV, WMA, APE, WavPack (`.wv`), MKA, AC3 and DTS; playlists M3U (`.m3u`, `.m3u8`).
- **Command line**: the installer and other scripts can do the same with `metalmpv.exe --register` and `metalmpv.exe --unregister`; the installer also turns the update check at start-up on or off with `metalmpv.exe --updates on` or `--updates off`.

</details>

### Settings

The settings window (`F5` or the gear button) lists the categories on the left and shows the settings of the chosen one on the right in groups: each row names a setting, explains it underneath and holds its control on the right; the round arrow at the right of a slider puts its value back to the default. **Reset** under the list puts the settings of the window back to their defaults (those of the Video, sound and subtitles panel are reset on the panel); the remembered positions, the recent files, the repeat mode and the playlist's place are kept.

The sound and the look of the subtitles are set on the [Video, sound and subtitles panel](#video-sound-and-subtitles-panel) and kept between runs. The **Keyboard shortcuts** category lists every action with its keys, which can be changed (see [Keyboard shortcuts](#keyboard-shortcuts)). The volume, the window and the playlist's visibility and width are remembered between runs.

<details>
<summary>General</summary>

| Setting | Default | Meaning |
|---|---|---|
| Language | as in Windows | "As in Windows" follows the language of Windows |
| Theme | graphite | The colours of the title row, the control bar, the playlist and the windows, all of them dark: black, midnight blue, plum, forest green, espresso, graphite or dimmed (the list shows a sample of each); the ground under the picture stays black |
| Accent colour | the theme's | The theme's own colour (the first swatch, following the theme: teal for black, purple for plum, green for forest green, orange for espresso, blue for the others), blue, teal, green, orange, red, pink, purple, graphite, or a colour of one's own (the last swatch, a colour wheel: a picker with a field for the code, shown as `#RRGGBB`, `RGB(r, g, b)` or `HSL(h, s%, l%)` by a click on its name and taking any of them, and fields for red, green and blue, 0–255): the Play button, the seek bar and the volume, the switches, the playing file of the playlist and the selection, and the screen of the icon in the window, on the taskbar button of the running player and on the start screen (the icon of the program's file and of its shortcuts stays blue) |
| Layout | full | Full, without the title row, compact or only the picture; `8` switches the layouts, `7` leaves only the picture and brings the layout back |
| Over the other windows | never | Never, always, or while a file plays (not paused); `Ctrl+T` switches it |
| Window when a file opens | keeps its size | Keeps its size, fitted to the picture (the black bars taken off, the width kept, as `` ` `` does) or 100 % of the video (a pixel of the video on a pixel of the screen, made smaller if the screen is, as `2` does); not while maximised or in fullscreen, nor for sound alone |
| Snap to the screen's centre | on | While the window is moved, its centre is drawn to the screen's centre, across or up and down, when it comes within 8 pixels of it; moved on, it comes away |
| Several copies | off | Each start of the player and each file opened from Explorer open a window of their own; the files of one selection still open together in one window. Off: they go to the window already open. The copies keep the same settings: each saves what was changed in it, and the positions of the files are merged |
| Add the folder's files | off | One opened file brings the media files of its folder into the playlist |
| Only for audio | off | Shown while the previous setting is on: only an audio file brings its folder's files, and only the audio ones (an album's tracks); a video opens alone |
| Channel logos | on | The pictures an IPTV list gives its channels are fetched from their sites for the visible rows of the playlist, only over HTTPS and never from the local network, at most 512 KB each, PNG, JPEG or WebP only, and kept for 30 days in the `logos` folder next to the settings |
| On-screen messages: show messages | on | The line in the top left corner after a seek, a volume change and the like; off, only errors, files saved and the line saying where the data of an incomplete file ends are shown |
| On-screen messages: font | default | A font installed in Windows, for the line in the top left corner; the list of fonts has a search field at its top |
| On-screen messages: size | 100 % | 50–200 % of the usual size, which follows the height of the picture |
| On-screen messages: shown for | 2 s | How long a message stays on the screen (0.5–10 s); it fades out in its last 0.4 s |
| On-screen messages: look | yellow letters, thin black outline, shadow | As for the subtitles: the colour of the letters and of the outline, the outline's thickness (0–4), the shadow (0–4), bold letters, and a slightly see-through box of the outline's colour in place of the outline, the thickness then being its margin; **Default** brings the yellow line back; a sample line under them shows the font, the size and the look |

</details>

<details>
<summary>Playback</summary>

| Setting | Default | Meaning |
|---|---|---|
| Go on from where it stopped | on | A file of 5 minutes or more opened again starts where it was left, with a message on the screen; `Home` goes to the beginning. A file watched to its last 30 seconds, or stopped in its first 10 seconds, starts from the beginning. The last 500 files are remembered; **Forget all** clears the list |
| Remember the recent files | on | The start screen lists the last thirty files played, those that do not fit scrolling in the list; when off, none are kept and the list is cleared |
| Restore the playlist | on | A start without files shows the playlist of the last run, the entry that played current; when off, the playlist is not kept |
| Left / Right | 10 s | The step of `←` and `→`, on keyframes |
| Ctrl+Left / Right | 60 s | The step of `Ctrl+←` and `Ctrl+→`, on keyframes |
| Frames over the seek bar | on | Over the seek bar, the frame near the time under the pointer (the nearest keyframe, taken by a second, processor-only copy of the engine once the bar is first pointed at); for files on the computer with a picture, not addresses |
| Marks on the seek bar | on | Cuts in the seek bar where the chapters start; also in the context menu |
| Stay in the file | on | A file whose download has not finished shows its whole length, but its data ends earlier. Where the data ends, whether reached by playing or by a seek past it, playback stops, paused, with a message on the screen that stays until playback goes on; Play then goes on from where there was data (the place before the seek, or the end of the data, which may have grown meanwhile). When off, the file ends there and the next one in the playlist plays. An end within the last 15 seconds is taken as the end of the file. In a format whose duration may be an estimate (MP3, AAC and the like, unlike MKV and MP4), an early end counts as missing data only where the file shows it: zeros where data is to come, as a download keeps the room for it, or fewer bytes than its header declares; elsewhere it is the end of the file |
| Media keys | always | Always (also while another window is active, through Windows' media controls), while the player is active, or off: the player takes none and they go on to Windows and the other programs |

</details>

<details>
<summary>Tracks</summary>

| Setting | Default | Meaning |
|---|---|---|
| Sound: languages | none | Up to three languages in order: a file opened for the first time plays the first of them it has; none of them, or none chosen, the track the file marks |
| Sound: load from the folder | names with the video's | Sound files loaded with a video as its audio tracks, from its folder and its `Audio`, `Sound`, `Sounds`, `Rus Sound`, `Audio Rus` or `Звук` folder: the same name (`Film.mka`), names with the video's in them (`Film.RUS.ac3`), all in the folder, or none. Such a track plays first; nothing is loaded for sound files |
| Subtitles: shown | as the file marks them | As the file marks them (a default or forced track), off, forced only (the signs and the lines in other languages), or in the languages below |
| Subtitles: languages | none | Up to three, for "In the languages below": the first of them the file has; none of them, only forced subtitles in the sound's language |
| Subtitles: load from the folder | the same name | Subtitle files loaded with a video, from its folder and its `Subs`, `Subtitles` or `Sub` folder: the same name (`Film.srt`), names with the video's in them (`Film.rus.srt`, `Film.Forced.ass`), all in the folder, or none |
| Remember the tracks | on | A file opened again plays the audio track and the subtitles (or no subtitles) chosen in it last time, whatever its length (sound and subtitles from a file of their own by that file, loaded again if needed); kept for files with more than one audio track or with subtitles |
| Like tracks in new files | on | A file opened for the first time plays the audio track and the subtitles most like those last chosen by hand: the same title first, else the same language, never a track in another language, and among equals forced subtitles or a commentary as the last one was or was not; subtitles turned off by hand stay off, and no subtitles are chosen while **Subtitles: shown** is off. Meant for series: the voice-over chosen in one episode plays in the next. Nothing alike leaves the usual choice. The second subtitles last chosen are picked alike in every file opened, also one played before, while subtitles are shown |

</details>

<details>
<summary>Video and Updates</summary>

| Category | Setting | Default | Meaning |
|---|---|---|---|
| Video | Hardware decoding (GPU) | on | Decoding on the graphics card where possible; the decoder in use is shown below |
| Video | Scaling | standard | How the picture is enlarged or reduced to the window: **Fast** (bilinear, for a weak graphics card), **Standard** (mpv's own) or **High quality** (polar Lanczos, sharper and heavier on the graphics card) |
| Video | Smooth motion | off | Frames are shown to the refresh rate of the screen the window is on and blended between them, so 24 fps on a 60 Hz screen does not judder; the sound is resampled a little to keep pace. The information window then says *to the screen's beat* by the frame rate and counts the frames that missed it. Also on a key of one's own |
| Video | Shaders | on | mpv's user shaders (`.glsl`, `.hook`), added with **Add…**, run in the order of the list (the arrows move them; a file no longer there is marked); the switch, also on a key of one's own, turns them all off without losing the list |
| Video | Monitor's colour profile | on | Colours are converted to the ICC profile Windows has for the monitor the window is on (Display settings, Colour management), so they are true on a wide-gamut or calibrated screen; the profile found is shown below. A monitor without a profile of its own, or one whose colours Windows manages itself (HDR), shows the picture as before |
| Video | File name at the top | on | A strip with the file's name across the top in fullscreen, shown while the pointer is near the top edge |
| Video | Panel transparency | 12 % | Transparency of the control bar and the file's name over the picture in fullscreen, 0–80 % |
| Video | Information over the picture: show | off | The file information's chips in the picture's top right corner (`Ctrl+I`), see [File information](#file-information) |
| Video | Information over the picture: in brief | off | One row of what plays instead of every chip |
| Video | Information over the picture: transparency | 40 % | Of the chips' ground, 0–100 %; the text stays |
| Video | Saving a frame: folder | Pictures\MetalMPV | Where **Save the frame** writes; **Choose…** picks another folder, **Default** goes back |
| Video | Saving a frame: format | PNG | PNG keeps every pixel; a JPG file is several times smaller, at a little loss |
| Video | Video map: frames | 4 × 4 | Columns × rows of the [video map](#video-map) |
| Video | Video map: width | 1536 px | The whole picture's width, 1024 to 3840 |
| Video | Video map: format | JPG | As for a frame |
| Video | Video map: the file's details on top | on | The name, duration, picture size, codec, frame rate and file size over the frames |
| Video | Video map: copy to the clipboard | on | The map is also put on the clipboard |
| Updates | Check at start-up | off | See [Update check and privacy](#update-check-and-privacy); **Check now** asks at once, and the date of the last check is shown |

</details>

## Keyboard shortcuts

The keys below are the defaults; they can be changed in the settings (**Keyboard shortcuts**). A seek on keyframes is instant, since nothing has to be decoded before the frame shown; it lands on the keyframe nearest to the target, and the on-screen line reports where. An exact seek decodes from the previous keyframe up to the target frame.

<details open>
<summary>Playback and seeking</summary>

| Key | Action |
|---|---|
| `Space` | Play / pause |
| `←` / `→`, the mouse's back / forward buttons | Back / forward by the short step (10 s), on keyframes; the mouse's buttons with `Ctrl` or `Shift` as the arrows |
| `Ctrl+←` / `Ctrl+→` | Back / forward by the long step (60 s), on keyframes |
| `Shift+←` / `Shift+→` | Back / forward by 1 s to the exact frame |
| `,` / `.` (or `D` / `F`) | Previous / next frame |
| `Home` / `End` | Start / end of the file |
| `Alt+M` | A DVD's menu (see [DVD menus](#dvd-menus)); while a menu is shown, the arrows, `Enter` and `Backspace` are its keys |
| `Ctrl+Page Up` / `Ctrl+Page Down` | Previous / next chapter (more than 5 s into a chapter, back to its start; before the first, the file's start; past the last, a message says so) |
| `Page Up` / `Page Down` | Previous / next file of the playlist |
| `C` / `X` / `Z` | Faster / slower / normal speed (0.25× to 4×, the voice keeps its pitch; also the **Speed** submenu of the context menu) |
| `Tab` | Shows the position, the duration and the chapter playing on the screen, going on while it is shown |
| `Ctrl+G` | Go to time: a window for a time in the file |
| `Ctrl+Shift+C` | Copy the time playing to the clipboard (`1:23:45`) |
| `Ctrl+B` | Add a bookmark at the position playing (the **Bookmarks** submenu of the context menu) |
| `[` / `]` | A-B repeat: start / end at the position playing |
| `\` | A-B repeat off |
| `Ctrl+Shift+S` | Save the A-B stretch as a file |
| `R` | Repeat: off, the file, the list |
| Media keys | Play/Pause, Stop, Previous and Next of a keyboard, a headset or a remote, also while another window is active (through Windows' media controls, whose flyout over the volume's shows the title playing); see the **Media keys** setting |

</details>

<details>
<summary>Sound and subtitles</summary>

| Key | Action |
|---|---|
| `↑` / `↓`, mouse wheel | Volume up / down |
| `M` | Mute |
| `T` | The audio and subtitles window |
| `U`, `F7` | The Video, sound and subtitles panel |
| `A` | Next audio track |
| `S`, `J` | Next subtitles; after the last, none |
| `Shift+S` | Next second subtitles, at the top; after the last, none |
| `V` | Subtitles off, and on again |
| `Ctrl+=` / `Ctrl+-` | Sound later / earlier by 100 ms against the picture |
| `Ctrl+0` | Sound back in sync |
| `Shift+.` / `Shift+,` | Subtitles later / earlier by 100 ms (`>` and `<`) |
| `Shift+0` | Subtitles back in sync |
| `Ctrl+Shift+←` / `Ctrl+Shift+→` | The subtitle line before / after the one on screen shown now (the delay set for it) |
| `E` / `N` / `B` | Equalizer / normalization / clearer speech on or off |
| `Shift+B` | Stereo to 5.1 on or off |

</details>

<details>
<summary>Picture and window</summary>

| Key | Action |
|---|---|
| `Enter`, `Alt+Enter`, `F11`, double click | Fullscreen |
| `1` / `2` / `3` / `4` | Window for the picture at 50 % / 100 % / 150 % / 200 % of the video's size |
| `5` | The largest window the screen holds, without black bars |
| `` ` `` | Window fitted to the picture, without black bars |
| `6` | Fullscreen without black bars (the picture cropped); again, with them |
| `7` | Only the picture, without the title row, the control bar and the playlist; again, the interface returns |
| `8` | Interface: full, without the title row, compact, only the picture, in turn (also in the context menu) |
| `0` | Mini player over the other windows; again, the player's window returns |
| `Ctrl+T` | Over the other windows: never, always, while playing (also in the settings and the context menu) |
| `Ctrl+E` | Save the frame (into Pictures\MetalMPV unless another folder is chosen) |
| `Ctrl+C`, `Ctrl+Insert` | Copy the frame to the clipboard as shown (turned, with its aspect ratio), without subtitles (also in the context menu); with text selected in the file information, the text is copied |
| `Ctrl+M` | Save a [video map](#video-map): frames of the whole file on one picture, also copied to the clipboard |
| `Q` | Reset the picture's settings: colour, zoom, filters, turns (as **Reset all** on the panel's Video tab) |
| `Ctrl+R` | Turn the picture 90° clockwise |
| `Ctrl+A` | Aspect ratio in turn: as in the file, 4:3, 16:9, 16:10, 1.85:1, 2.35:1, 2.39:1 |
| `Ctrl+D` | Deinterlacing: auto, on, off |
| `Ctrl+1` / `Ctrl+2` | Brightness down / up; `Ctrl+3`/`Ctrl+4` contrast, `Ctrl+5`/`Ctrl+6` gamma, `Ctrl+7`/`Ctrl+8` saturation |
| `Alt+=` / `Alt+-` | Zoom the picture in / out |
| `Alt+arrows` | Move the picture |
| `Alt+Backspace` | The picture's zoom and position as they were |

</details>

<details>
<summary>Files, playlist and program</summary>

| Key | Action |
|---|---|
| `Ctrl+O` | Open files |
| `Ctrl+U` | Open an address: a direct link to a video or a stream |
| `Ctrl+V`, `Shift+Insert` | Open the files copied in Explorer or the address on the clipboard |
| `L`, middle click on the picture | Show or hide the playlist; in fullscreen, over the right side of the picture (while comparing two videos the middle button drags the picture instead) |
| `Delete` | Remove the selected playlist entries |
| `Ctrl+F` | Search the playlist |
| `Insert` | Add files to the playlist |
| `Ctrl+S` | Save the playlist as M3U8 |
| `I` | The file information window |
| `Ctrl+I` | The information's chips over the picture |
| `F5`, `Ctrl+,` | Settings |
| `F1` | About |
| `Esc` | Closes the file information window, else the tracks window, else the Video, sound and subtitles panel, else the playlist shown in fullscreen, else leaves fullscreen, else ends the comparison of two videos, else leaves the mini player, else brings the interface back after `7`, else closes the program |

</details>

<details>
<summary>Comparing two videos</summary>

| Key | Action |
|---|---|
| `Ctrl+Shift+O` | [Compare](#comparing-two-videos) the video playing with another |
| `K` | Split line, side by side or flip |
| `G` | Flip: A or B |
| `W` | Swap the sides (in the flip, as `G`) |
| `Alt+.` / `Alt+,` | B a frame forward / back against A; with `Ctrl+Alt`, ten frames |
| `Alt+0` | B without a shift |
| Mouse wheel over the picture | Zoom about the point under the pointer (while comparing) |
| Middle mouse button held down | Drag the zoomed picture (while comparing) |

</details>

<details>
<summary>Changing the keys</summary>

In the settings, the **Keyboard shortcuts** category lists the actions in groups, each with its keys:

- A click on a key waits for the key combination (or the mouse's back or forward button, with `Ctrl`, `Alt` or `Shift` if wanted) that takes its place, **+** adds one more, the cross removes it, and `Esc` gives up.
- A combination another action had is taken from that action, and the page says so, with **Undo** beside.
- A search field above the groups leaves the actions whose name or keys contain the text typed.
- The round arrow at the right of an action puts its own keys back (taken from the action that had them, with Undo), and **Reset the keys** puts them all back. The menus and tooltips show the keys as they are set.
- A few actions without a default key can be given one: Stop, A-B repeat: start, end, off (one key for the three in turn), Sleep timer (the lengths and off in turn), Load subtitles, Load an audio track, Equalizer, Reset the equalizer (flat, off), Reset the subtitles' look, Chapter marks on the seek bar, Shaders on or off, Smooth motion on or off, Time: both, elapsed, remaining, Shuffle, Sort and Clear the playlist, Show the file in its folder, Open the folder of saved frames, Save the cover…, Playlist in a window of its own / in the player, IPTV groups in the playlist, How far files were watched in the playlist, Minimize, Maximize, Close the program and End the comparison.
- The mouse wheel, the double and middle clicks and the media keys stay as described; `Ctrl+V` and `Shift+Insert` cannot be chosen, and `Ctrl+Insert` is taken as `Ctrl+C`.

</details>

## Update check and privacy

The update check is optional. The installer offers it as a task, selected for a first installation; the portable copy has it off by default; **Check at start-up** on the Updates page of the settings turns it on or off at any time. When it is on, the program asks the GitHub Releases API (`api.github.com`) for the latest release at most once a day; **Check now** on the same page asks at once. The request carries nothing but the program version in its `User-Agent` header, and nothing is downloaded at this stage. When a newer release exists, a button with its version appears in the title row; its menu opens the release page in the browser and, in an installed copy, installs the update (also offered on the Updates page): the installer is downloaded from the release into the temporary folder, its size and SHA-256 are checked against the release, then the player closes, the installer runs with its progress window only, keeping the choices of the previous installation, and the player starts again. A portable copy offers the release page only.

Otherwise the program accesses the network only for what is opened: an address or a playlist with addresses is played from its server, and with **Channel logos** on, the logos named by an IPTV list are fetched from their sites (over HTTPS only, never from the local network; see the settings). The streams of an IPTV list come from whoever runs its servers, which see the address of the computer and what it plays. `youtube-dl`/yt-dlp is not used.

## Building

Requirements: Windows 10 or later, a stable Rust toolchain (MSVC target, 2024 edition), the Visual Studio 2022 Build Tools with the C++ workload and Python 3. For `build.py`, [uv](https://docs.astral.sh/uv/).

```
uv run build.py          # target\release\metalmpv.exe with libmpv-2.dll next to it
cargo test
```

<details>
<summary>How the build works</summary>

`build.py` closes a `metalmpv.exe` running from the project's `target` folder, because it would lock the file, fetches libmpv when it is missing (`tools/get_libmpv.py`) and runs `cargo build --release`. `tools/get_libmpv.py` downloads a pinned build of libmpv from [zhongfly/mpv-winbuild](https://github.com/zhongfly/mpv-winbuild) and the standalone `7zr.exe` of 7-Zip to unpack it, checks both against their SHA-256 and puts them into `vendor` (not in the repository); `build.rs` copies the DLL next to the executable. The executable links the C runtime statically (`.cargo/config.toml`) and loads libmpv at run time, so it needs nothing beyond Windows and `libmpv-2.dll`.

</details>

<details>
<summary>Setting up the environment and the source layout</summary>

The tools can be installed with winget:

```
winget install Rustlang.Rustup Microsoft.VisualStudio.2022.BuildTools Python.Python.3.12 astral-sh.uv JRSoftware.InnoSetup
```

The C++ workload of the Build Tools ("Desktop development with C++") is selected in the Visual Studio Installer.

| Path | Contents |
|---|---|
| `src/main.rs` | Command line, start of the engine, window options |
| `src/app.rs` | The window: layout, commands, events |
| `src/mpv/` | libmpv's C API and its safe wrapper |
| `src/player.rs`, `src/video.rs` | Playback state and commands; rendering into the window |
| `src/playlist.rs`, `src/input.rs`, `src/keymap.rs`, `src/format.rs` | Playlist, commands and keys, texts of times and of the on-screen line |
| `src/ui/` | Title row, control bar, playlist, on-screen line, dialogs |
| `tools/` | libmpv download, release script, installer script, icon export |

</details>

## Installer and release

The release script builds the executable, the installer and the portable archive. It needs [Inno Setup 6](https://jrsoftware.org/isinfo.php).

```
python tools/make_release.py              # libmpv, tests, release build, installer, archive
python tools/make_release.py --no-tests   # the same without cargo test
python tools/make_release.py --install    # then a silent installation over the installed copy
```

<details>
<summary>The release procedure</summary>

The script writes the files to `dist` and takes the version from `Cargo.toml`. The installer script is `tools/setup.iss`; `metalmpv.exe --export-icon <file.ico>` writes the installer icon.

Releases on GitHub are built by the **Release** workflow (`.github/workflows/release.yml`). Between releases the version in `Cargo.toml` carries `-dev`. A release drops the suffix (after `python tools/notices.py` if `Cargo.lock` has changed: a test checks the notices), is committed as `Version X.Y.Z`, and pushing a matching tag publishes it with the installer and the portable archive; the next version with `-dev` follows:

```
git tag v0.1.0
git push origin v0.1.0
```

The workflow stops if the tag does not match the version in `Cargo.toml` or the version still carries a suffix such as `-dev`. Running the workflow manually (Actions → Release → Run workflow) builds the files and attaches them to the run, without making a release.

</details>

## Built with

- [mpv / libmpv](https://mpv.io): decoding, playback and rendering of every file;
- [mpv-winbuild](https://github.com/zhongfly/mpv-winbuild) and [mpv-winbuild-cmake](https://github.com/shinchiro/mpv-winbuild-cmake): the Windows build of libmpv that is shipped and the scripts it is made with;
- [egui / eframe](https://github.com/emilk/egui): the user interface and the window;
- [Lofty](https://github.com/Serial-ATA/lofty-rs): the covers stored in tags;
- [image](https://github.com/image-rs/image): decoding the covers;
- [fontdb](https://github.com/RazrFalcon/fontdb): the list of the system's fonts;
- [7-Zip](https://www.7-zip.org): unpacking libmpv during the build;
- [Inno Setup](https://jrsoftware.org/isinfo.php): the installer.

## License

MIT, see [LICENSE](LICENSE). The included `libmpv-2.dll` is licensed under the GNU GPL version 3, so the program as distributed with it is subject to the terms of that license; the sources and details are listed in [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md). The licences and copyright notices of the Rust libraries and fonts compiled into the program are in [licenses/THIRD_PARTY_NOTICES.txt](licenses/THIRD_PARTY_NOTICES.txt). The program shows all of these texts in its About window (**MIT License** and **Third-party licenses…**), with a search over them, and the installer and the portable archive include them as files.
