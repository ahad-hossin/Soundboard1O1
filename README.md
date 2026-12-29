# Soundboard1O1

A soundboard for Windows. It plays clips to your speakers and to a virtual microphone at the same time, so people in Discord or in your game hear the same thing you do. Your own voice goes through the same virtual mic, which means Discord only needs one input device.

You can trigger sounds by clicking, with global hotkeys while a game is focused, or from your phone.

I made this because I couldn't find a soundboard app that was lightweight and still had the features I wanted.

![Soundboard main window with sound tiles, folders and hotkeys](screenshots/01-main.png)

## Try it

Download the installer from the [latest release](https://github.com/ahad-hossin/Soundboard1O1/releases/latest) and run it. You need 64-bit Windows 10 or 11.

The installer isn't code-signed, so Windows SmartScreen may warn you. Click "More info", then "Run anyway".

The virtual microphone uses [VB-Cable](https://vb-audio.com/Cable/), donationware by VB-Audio. If you don't have it, Soundboard downloads it on first launch and Windows asks for permission to install it. You can refuse and still play sounds to your speakers. There's a button in Settings to install it later.

Then:

1. In Discord or your game, set the microphone to `CABLE Output (VB-Audio Virtual Cable)`. If it isn't listed, restart your PC.
2. Drag some mp3, wav, ogg or flac files onto the window.
3. Click a tile.

Soundboard picks your speakers and microphone for you. Change them in Settings if it guessed wrong.

<img src="screenshots/05-settings.png" alt="Settings panel with speakers, virtual mic and microphone" width="700">

## Features

### Playing sounds

- Click a tile to play it and click again to restart it. Different sounds can overlap.
- Each sound can have its own global hotkey. Stop All is `Ctrl+Shift+F12` unless you change it.
- Volume is per sound, up to 200% for quiet clips, with a master volume on top.
- Your microphone is mixed in with the sounds and has its own gain slider. You won't hear yourself on your speakers.

### Editing and organizing

- Right-click a tile and choose Trim audio to cut a clip on its waveform. The original file isn't changed, so you can reset the trim later.
- Bass boost is in the same menu, from 0 to 100%.
- Tiles get different colors automatically. You can pick another color or use an image.
- Drag tiles to reorder them, or group them into folders. Ctrl+click selects several tiles to move at once.

<img src="screenshots/02-tile-menu.png" alt="Right-click menu on a sound tile" width="700">

<img src="screenshots/03-trim-editor.png" alt="Trim editor with a waveform" width="700">

### Adding a sound from a link

Click From link and paste a URL from YouTube, Instagram, Facebook or another site [yt-dlp](https://github.com/yt-dlp/yt-dlp) supports. Videos can be up to 10 minutes long.

This needs yt-dlp and ffmpeg. The installer offers to get both. To install them yourself:

```powershell
winget install -e --id yt-dlp.yt-dlp
```

```powershell
winget install -e --id Gyan.FFmpeg
```

### Phone remote

Open the Remote panel and scan the QR code. Your phone shows the same tiles and folders in its browser, with nothing to install. Tap a tile to play it, or hold it to change its volume.

<p>
  <img src="screenshots/04-phone-remote-panel.png" alt="Remote panel with a QR code" height="400">
  <img src="screenshots/06-phone.png" alt="Phone remote in a mobile browser" height="400">
</p>

The phone and PC have to be on the same Wi-Fi. If the page won't load, press Allow through Windows Firewall in the Remote panel.

You can set a 4 to 8 digit PIN to stop other people on your Wi-Fi from playing sounds. The connection isn't encrypted, so don't use the remote on a network you don't trust.

### Tray

Closing the window keeps Soundboard running in the tray. You can turn that off in Settings, or have it start with Windows.

## How to run the code

You need:

- [Node.js](https://nodejs.org/) 20 or newer
- [Rust](https://rustup.rs/) (stable, MSVC toolchain)
- Visual Studio Build Tools 2022 with the "Desktop development with C++" workload

```powershell
npm install
```

```powershell
npm run tauri dev
```

Run the tests:

```powershell
npm test
```

```powershell
cargo test --workspace
```

Build the installer, which ends up in `target/release/bundle/nsis/`:

```powershell
npm run tauri build
```

To work on the phone page without the desktop app, start it with fake sounds. The PIN at the end is optional.

```powershell
cargo run -p soundboard-core --example remote_dev 1234
```

## How I made it

I learned Rust from YouTube tutorials.

The app is built with [Tauri 2](https://tauri.app/). The code is in three parts:

- `core/` is a Rust library for audio, hotkey rules, settings and the phone server. It uses rodio for playback and axum for the server.
- `src-tauri/` connects that library to Windows: the tray, global shortcuts, firewall rule and VB-Cable setup.
- `src/` is the desktop interface, in React and Tailwind.

The phone page is one HTML file with no framework, in `core/src/remote/page.html`.

Discord screen share, Medal and OBS can record the audio of a single app. With an ordinary output stream they would pick up your voice from Soundboard as well as from your microphone, so listeners would hear you twice. Soundboard opens the virtual mic in WASAPI exclusive mode to avoid this, because those tools can't record an exclusive stream. The catch is that no other app can play into `CABLE Input` while Soundboard is using it.

Short sounds are decoded ahead of time so they start quickly. Anything longer than 30 seconds is streamed from the file to save memory.

Your settings and copies of your sounds are in `%APPDATA%\com.yokitori.soundboard\`.

## License

[GPL-3.0-or-later](LICENSE). Copyright (c) 2026 Ahad Hossin (Yokitori).
