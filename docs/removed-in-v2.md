# What v2 removed

DWNDO started from Mister Download Manager 0.5.2 with its full feature surface. The v2 line keeps the download manager core and drops the rest, so the app has fewer settings, less code and one job done well.

## Features no longer in the app

- **Torrent downloads**: magnet links, `.torrent` files, file choosing and sharing.
- **Debrid service accounts**: Real-Debrid, AllDebrid and Premiumize.
- **Phone remote control**: pairing, and sending downloads to another DWNDO on your network.
- **Video, gallery and helper-tool downloads**: the yt-dlp video window, gallery-dl picture downloads, and the ffmpeg and other helper tools.
- **RSS feeds** and their automatic downloads.
- **Archive extraction**: zip, 7z and rar files are downloaded as files, not unpacked.
- **Theme files and the renderer picker**: custom `.toml` themes, Base16/pywal colours, choosing the renderer, sounds, and `.ef2` import/export. The theme menu goes too: the app runs in the DWNDO look, and light or dark follows Dark Mode support and Always dark; the new shell brings its own theme switch.
- **The headless server and the MCP server** for AI assistants (the automation API stays, for scripts).
- **Extra command line commands**: the torrent, video, gallery and install commands, `pair`, and `--direct` are gone; `dwndo-cli` keeps the download commands.
- **The extension's video overlay**: the download button over videos and the media list. The extension still catches direct file downloads and hands them to the app.

The in-app user guide and this documentation describe only what remains; the upstream project's pages for the removed features are deleted.

## What happens to your old data

On its first start, v2 migrates a v0.1 data folder:

- **Downloads**: records of the removed kinds (torrent, video, gallery, remote) are skipped. They are not shown and not rewritten. **Their downloaded files on disk are never touched or deleted.**
- **Settings**: settings of removed features are ignored, and the settings file is rewritten in the new format. Your language, folders, speed limit, queue and schedule settings carry over.
- **Debrid accounts**: the accounts are removed from the settings, and their saved credentials are deleted from the Windows Credential Manager. Only the debrid entries are removed: site logins and other saved secrets stay. If the keychain is locked at that moment, they are removed on a later save.
- **Log**: the app's log says how many downloads were skipped and how many debrid accounts were removed.

Nothing else in `%APPDATA%\dwndo` is deleted. If you want to keep the removed records, copy the data folder before the first v2 start.

## The browser extension

Update the extension together with the app. An older extension's video overlay and media list have no app side in v2; direct-file capture and the connection status keep working after an update.
