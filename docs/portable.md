# Portable mode

[← Back to docs index](README.md)

The portable copy of DWNDO runs from any folder, including a USB stick, without installing anything.

## How it works

`DWNDO-<version>-portable.zip` holds the same programs as the setup, plus a folder named `data` next to `dwndo.exe`. When that folder is there and DWNDO can write to it, DWNDO is in portable mode:

- The download list, settings, helpers for video and galleries (yt-dlp, ffmpeg, gallery-dl), torrent data, your [theme files](themes.md) (`data\themes`) and the logs are kept in `data`, not in your Windows profile.
- Passwords (Sites Logins, the proxy's, debrid accounts) stay in `data` too, instead of in Windows Credential Manager. They are sealed for your Windows account: on another computer, or another account, type them again (and sign in to a debrid account again).
- Nothing is written to the registry.

Delete the `data` folder (or make it read-only) and the same copy behaves like an installed one: it keeps its data in `%APPDATA%\dwndo`.

## Set it up

1. Download `DWNDO-<version>-portable.zip` from [Releases](https://github.com/abirstudio/DWNDO/releases).
2. Unzip it where you want DWNDO to live, for example `E:\DWNDO` on a USB stick.
3. Run `dwndo.exe` from there.

On the first start DWNDO asks for the language; see [Languages](languages.md).

## What is different

- **Downloads still go to the computer's Downloads folder** unless you change it. To keep them with DWNDO, set each category's folder in **Options → Save to**. [Carry DWNDO on a USB stick](guide-usb-stick.md) shows how.
- **Launch DWNDO on startup** in **Options → General** is greyed: starting with Windows needs the registry.
- **Browser integration needs the installer.** The browser finds DWNDO's helper through the registry, so a portable copy can't take downloads from the browser. Use **Add URL**, the clipboard or the drop target instead (see [Adding downloads](adding-downloads.md)).
- **Tasks → Torrent settings → Open magnet links and .torrent files with DWNDO** does write to the registry, for your Windows account only. Leave it off to keep the portable copy registry-free.

## Moving between computers

The list keeps each download's full folder path. If Windows gives the USB stick a different drive letter on another computer, check **Options → Save to**, and expect downloads saved under the old letter to be missing until the letter matches again. When DWNDO is about to save into a folder that doesn't exist, it asks whether to create it.

Quit DWNDO with **Tasks → Exit** before you unplug the stick, so it saves the list.

## Next steps

- [Tutorial: carry DWNDO on a USB stick →](guide-usb-stick.md)
- [Getting started →](getting-started.md)
- [Options → Save to →](options.md#save-to)
