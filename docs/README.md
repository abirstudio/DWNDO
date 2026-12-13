# DWNDO documentation

DWNDO is a free download manager for Windows 10 and 11 (x64). It is laid out the familiar way: a toolbar, categories on the left, one list of downloads and a browser extension that hands downloads to it. This documentation covers the Windows 0.1.0 release; inherited Linux and macOS code paths are not shipped in it.

These pages explain each part of the program. The tutorials walk through the things people do most, one task each.

Pages inherited from the upstream project may still describe Linux or macOS details that do not apply here; 0.1.0 ships Windows builds only.

![The main window](images/main-light.webp)

## Start here

- **[Getting started](getting-started.md)** — install DWNDO (setup or portable ZIP on Windows 10/11 x64), choose a language and find your way around the main window.
- **[Your first download](guide-first-download.md)** — a two-minute walk-through from copied link to opened file.

## Downloading

- **[Adding downloads](adding-downloads.md)** — Add URL, the clipboard, the drop target, batch downloads and lists of links, and Start Download versus Download Later.
- **[Link grabber and archives](link-grabber.md)** — many links at once, in packages; zip, 7z and rar archives extracted when they are downloaded.
- **[Browser integration](browser-integration.md)** — the extension bundled with DWNDO for Chrome, Edge, Brave and Firefox, which downloads it takes, and what happens when DWNDO isn't running.
- **[Run DWNDO without a window](server.md)** — the inherited `--headless` mode, built from source; DWNDO 0.1.0 ships no Docker images.
- **[Control DWNDO from your phone](remote-control.md)** — add links, magnets and torrents from a phone or another computer at home, and watch and control the list.

## Organising

- **[The download list](download-list.md)** — columns, filters, the categories tree, selecting many downloads, finding one, and deleting downloads with or without their files.
- **[Queues and the Scheduler](queues-and-scheduler.md)** — run downloads a few at a time, start and stop them by the clock, and turn the computer off when they are done.

## Speed and connections

- **[Connections and speed](connections-and-speed.md)** — the progress window, how DWNDO splits a file over several connections, resuming, and the Speed Limiter.

## Video and torrents

- **[Video downloads](video.md)** — download a video from its page (YouTube, Vimeo and many more) with yt-dlp.
- **[Image galleries](galleries.md)** — download a gallery's pictures (Wikimedia Commons, Flickr, DeviantArt and many more) with gallery-dl.
- **[Torrents](torrents.md)** — magnet links and .torrent files, choosing files, and sharing.
- **[Torrents and your security](torrent-security.md)** — what others can see, the network switches, blocklists, proxies.
- **[Debrid service accounts](debrid.md)** — Real-Debrid, AllDebrid and Premiumize: file-host links through your own account.

## Settings

- **[Options](options.md)** — every page of the Options window.
- **[Themes](themes.md)** — the built-in looks (Classic, Native, High contrast, Metro, Adwaita, Breeze, Luna, Aero, Aqua), and how to make your own in a text file.
- **[Languages](languages.md)** — the 86 interface languages, numbers and dates, right-to-left layouts, and how to help translate.
- **[Portable mode](portable.md)** — run DWNDO from a folder or a USB stick without installing it.
- **[Keyboard shortcuts](keyboard-shortcuts.md)** — every key the main window answers, and screen readers.
- **[Command line and automation](command-line.md)** — IDM's command-line switches, the `dwndo-cli` tool, and the automation API other programs can use.
- **[AI assistants (MCP)](ai-assistants.md)** — let Claude, Cursor, VS Code or another MCP assistant list, add, pause and remove your downloads.

## Tutorials

- **[Download a file](guide-first-download.md)** — copy a link, add it, open the file.
- **[Catch downloads from your browser](guide-catch-browser-downloads.md)** — set up the extension so clicked downloads go to DWNDO.
- **[Download overnight](guide-download-overnight.md)** — queue files and let the Scheduler start them at night.
- **[Resume a broken download](guide-resume-broken-download.md)** — continue after a cut connection, a crash or an expired link.
- **[Keep some speed for everything else](guide-keep-speed-for-everything-else.md)** — cap DWNDO so browsing and calls stay smooth.
- **[Download a video from a page](guide-video-from-page.md)** — pick a quality and save a video.
- **[Carry DWNDO on a USB stick](guide-usb-stick.md)** — the portable copy, with downloads saved to the stick.
- **[Find a download in a long list](guide-find-in-long-list.md)** — Find, Find Next and column filters.

## Help

- **[Crash reports](crash-reports.md)** — what the crash report window shows when DWNDO closes unexpectedly or stops responding, what a report contains, and how to send it.
- **[Troubleshooting](troubleshooting.md)** — what to check when a download fails, the browser doesn't hand over a download, or a schedule doesn't start.
- **[The browser and DWNDO aren't connected](browser-help.md)** — what the extension's red **!** means, reason by reason, and how to fix each.
- **[Releases](https://github.com/abirstudio/DWNDO/releases)** — download the latest version.
- **[Report a problem](https://github.com/abirstudio/DWNDO/issues/new/choose)** — or use **Help → Report a problem** in DWNDO, which fills in your version, system and how DWNDO was installed for you.

---

> Some screenshots in these docs come from the upstream project and show its classic look. DWNDO 0.1.0 starts in its own dark theme; the classic theme remains available in View → Theme.
