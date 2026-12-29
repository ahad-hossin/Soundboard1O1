# Soundboard1O1

A soundboard for Windows. It plays clips to your speakers and a virtual mic at the same time, so people in Discord or your game hear them too. You can play sounds with a click, a hotkey or your phone.

I made this because I couldn't find a soundboard app that was lightweight and still had the features I wanted.

![Soundboard main window with sound tiles, folders and hotkeys](screenshots/01-main.png)

## Install

1. Download the installer from the [latest release](https://github.com/ahad-hossin/Soundboard1O1/releases/latest) and run it. You need 64-bit Windows 10 or 11. The installer isn't code-signed, so Windows may warn you. Click "More info", then "Run anyway".
2. Open Soundboard and let it install [VB-Cable](https://vb-audio.com/Cable/), which is the virtual mic.
3. In Discord or your game, set the microphone to `CABLE Output (VB-Audio Virtual Cable)`. If it isn't listed, restart your PC.
4. Drag some mp3, wav, ogg or flac files onto the window and click a tile.

## Features

- Give any sound a hotkey that works while you're in a game. There's one to stop everything too.
- Set the volume of each sound, or all of them at once.
- Talk over your sounds. Your mic goes through the same virtual mic.
- Trim clips and boost the bass.
- Give tiles a color or an image, and sort them into folders.
- Paste a YouTube, Instagram or Facebook link to add its audio. This needs yt-dlp and ffmpeg, which the installer offers to get.

## Phone remote

Click Remote and scan the QR code with your phone. Both need to be on the same Wi-Fi. If the page won't load, press Allow through Windows Firewall in the same panel.

Set a PIN in Settings if you don't want other people on your Wi-Fi playing sounds. The connection isn't encrypted, so don't use the remote on a network you don't trust.

<p>
  <img src="screenshots/04-phone-remote-panel.png" alt="Remote panel with a QR code" height="400">
  <img src="screenshots/06-phone.png" alt="Phone remote in a mobile browser" height="400">
</p>

## Build it yourself

You need [Node.js](https://nodejs.org/) 20+, [Rust](https://rustup.rs/) (stable, MSVC) and Visual Studio Build Tools 2022 with the C++ workload.

```powershell
npm install
```

```powershell
npm run tauri dev
```

```powershell
npm run tauri build
```

Built with [Tauri 2](https://tauri.app/), Rust and React.

## License

[GPL-3.0-or-later](LICENSE). Copyright (c) 2026 Ahad Hossin (Yokitori).
