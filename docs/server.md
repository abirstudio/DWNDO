# Run DWNDO on a server

DWNDO 0.1.0 is a Windows desktop release. The inherited source still has a `--headless` mode that
runs without a window on a server, but this release ships no server packages, Docker images or
Unraid templates, and the mode is not part of the tested 0.1.0 feature set. The notes below
describe what the source offers; build it with `cargo build --release` as in `BUILD.md`.

It is the same DWNDO as on a desktop: its list, categories, queues, Scheduler, speed limits and
torrents. You control it with the [remote control's page](remote-control.md) (from any phone or
computer on your network), the browser extension pointed at it, or its command line.

> **New:** the server mode is new in this version. Please
> [tell us how it goes](https://github.com/abirstudio/DWNDO/issues).

## Without Docker

On a machine where DWNDO was built from source:

```sh
dwndo --headless --data ~/dwndo-server --downloads /srv/downloads
```

| Flag | Or the variable | What it sets |
|---|---|---|
| `--data <folder>` | `DWNDO_DATA_DIR` | the list, settings, certificate and paired devices |
| `--downloads <folder>` | `DWNDO_DOWNLOADS` | where downloads go (each category's folder inside) |
| `--port <number>` | `DWNDO_REMOTE_PORT` | the remote control's port (8463) |
| `--listen <address>` | `DWNDO_REMOTE_LISTEN` | where it listens: every local network address unless given |
| `--hosts <names>` | `DWNDO_REMOTE_HOSTS` | names besides its addresses the page may be opened by |
| | `DWNDO_REMOTE_URL` | the page's address as you open it, shown with the pairing code |

The remote control is on in this mode (`DWNDO_REMOTE=off` turns it off). It stops cleanly, saving
its list, when the system stops it (`docker stop`, systemd, Ctrl+C). It works on Windows and Linux; Windows is the only platform this release is tested on.

The command line talks to it as to a desktop DWNDO, with the same data folder:
`DWNDO_DATA_DIR=~/dwndo-server dwndo-cli status` (once `api on`), `pair`, and adding
an address: `dwndo /d https://example.com/file.zip`.

## Send downloads from your browser

In the browser extension's menu, **Send downloads to → Another DWNDO (a server)**: type the server's address,
open it once in that browser to accept its certificate, then enter a pairing code (`pair`
above). Downloads the extension catches, and **Download with DWNDO** on a link,
then go to the server instead of this computer. The browser's cookies are not sent to the server:
a download that needs you to be signed in to a site stays with this computer.

## What a server doesn't do

- Video pages (yt-dlp) and image galleries need their helpers installed separately.
- Nothing opens a window: a download that would ask a question (a duplicate, files already
  there) takes the choice set in the settings, or isn't added.
- Don't publish the port on the internet; reach your home network through a VPN instead.
