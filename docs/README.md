# DWNDO documentation

DWNDO is a free download manager for Windows 10 and 11 (x64). It is laid out the familiar way: a toolbar, categories on the left, one list of downloads and a browser extension that hands downloads to it. This documentation covers the Windows 0.1.0 release; inherited Linux and macOS code paths are not shipped in it.

These pages explain each part of the program. The tutorials walk through the things people do most, one task each.

Pages inherited from the upstream project may still describe Linux or macOS details that do not apply here; 0.1.0 ships Windows builds only.

![The main window](images/main-light.webp)

## Start here

- **[Getting started](getting-started.md)** — install DWNDO (setup or portable ZIP on Windows 10/11 x64), choose a language and find your way around the main window.
- **[Your first download](guide-first-download.md)** — a two-minute walk-through from copied link to opened file.

## Downloading

- **[Adding downloads](adding-downloads.md)** — Add URL, the clipboard, batch downloads and lists of links, and Start Download versus Download Later.
- **[Browser integration](browser-integration.md)** — the extension bundled with DWNDO for Chrome, Edge, Brave and Firefox, which downloads it takes, and what happens when DWNDO isn't running.

## Organising

- **[The download list](download-list.md)** — columns, filters, the categories tree, selecting many downloads, finding one, and deleting downloads with or without their files.
- **[Queues and the Scheduler](queues-and-scheduler.md)** — run downloads a few at a time, start and stop them by the clock, and turn the computer off when they are done.

## Speed and connections

- **[Connections and speed](connections-and-speed.md)** — the progress window, how DWNDO splits a file over several connections, resuming, and the Speed Limiter.

## Settings

- **[Options](options.md)** — every page of the Options window.
- **[Languages](languages.md)** — the 86 interface languages, numbers and dates, right-to-left layouts, and how to help translate.
- **[Portable mode](portable.md)** — run DWNDO from a folder or a USB stick without installing it.
- **[Keyboard shortcuts](keyboard-shortcuts.md)** — every key the main window answers, and screen readers.
- **[Command line](command-line.md)** — the `dwndo-cli` tool and the command line switches.
- **[What v2 removed](removed-in-v2.md)** — the features DWNDO v2 no longer has, and what happens to your old downloads and settings.

## Tutorials

- **[Download a file](guide-first-download.md)** — copy a link, add it, open the file.
- **[Catch downloads from your browser](guide-catch-browser-downloads.md)** — set up the extension so clicked downloads go to DWNDO.
- **[Download overnight](guide-download-overnight.md)** — queue files and let the Scheduler start them at night.
- **[Resume a broken download](guide-resume-broken-download.md)** — continue after a cut connection, a crash or an expired link.
- **[Keep some speed for everything else](guide-keep-speed-for-everything-else.md)** — cap DWNDO so browsing and calls stay smooth.
- **[Carry DWNDO on a USB stick](guide-usb-stick.md)** — the portable copy, with downloads saved to the stick.
- **[Find a download in a long list](guide-find-in-long-list.md)** — Find, Find Next and column filters.

## Help

- **[Crash reports](crash-reports.md)** — what the crash report window shows when DWNDO closes unexpectedly or stops responding, what a report contains, and how to send it.
- **[Troubleshooting](troubleshooting.md)** — what to check when a download fails, the browser doesn't hand over a download, or a schedule doesn't start.
- **[The browser and DWNDO aren't connected](browser-help.md)** — what the extension's red **!** means, reason by reason, and how to fix each.
- **[Releases](https://github.com/abirstudio/DWNDO/releases)** — download the latest version.
- **[Report a problem](https://github.com/abirstudio/DWNDO/issues/new/choose)** — or use **Help → Report a problem** in DWNDO, which fills in your version, system and how DWNDO was installed for you.

---

> Some screenshots in these docs come from the upstream project and show its classic look. DWNDO starts in its own dark theme; light and dark follow the system or View → Dark Mode support and Always dark.
