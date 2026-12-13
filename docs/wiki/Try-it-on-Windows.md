# Try it on Windows

**Purpose.** Show TradoCraft to a customer on a single Windows PC without Docker, a server or an internet connection.

> **For evaluation only.** The demo is for one standard user on a Windows x64 PC. It uses local demonstration sign-in, runs on loopback and must stay there. Do not put real data in it. It is not a way to install TradoCraft at a customer.

## What it is

A bundle that includes PostgreSQL and Typst and runs the backend, a worker and the Flutter app on the PC, with fictitious tutorial data. Internally the launcher starts PostgreSQL on a free loopback port, the API with `AUTH_MODE=dev` and `SEED_DEV_DATA=true`, and the worker with `MAIL_TRANSPORT=files`.

## Prerequisites

- Windows x64 (the release notes name Windows 11 as the tested system).
- A writable folder with an ASCII-only path. Spaces are fine; avoid `%` and `!` in the path. The setup EXE refuses other folders; when your profile folder name is not ASCII it suggests `C:\TradoCraft Demo` instead of the default under `%LOCALAPPDATA%\Programs`.
- No administrator rights needed: the installer installs for the current user.

## Steps

1. Download the demo from the [release page](https://github.com/TradoCraft/TradoCraft/releases): the demo ZIP or the setup EXE (files named `tradocraft-demo-windows-x64*`). Verify the checksum ([[Upgrading-and-Verifying-Releases]]). The binaries are not Authenticode-signed, so SmartScreen may warn on first start.
2. ZIP: extract the **entire** ZIP to a writable folder and open `Start TradoCraft Demo.exe`. Setup EXE: run it; it adds Start menu shortcuts.
3. In the app, open **Tutorial** from the account menu to start the guided walkthrough.
4. Close the app to stop the local backend.

## Where things are

| What | Where |
|---|---|
| Your work (database, files, tutorial progress) | `%LOCALAPPDATA%\TradoCraft\Demo` |
| Logs | the `logs` folder there (for example `postgres.log`) |
| Demo e-mail | the `instance\outbox` folder there, as `.eml` files |

Uninstalling the application keeps the demo data.

## Reset

Close the demo, then use **Reset TradoCraft Demo** from the Start menu, or open `Reset TradoCraft Demo.cmd` from the extracted folder (it starts the launcher with `--reset`). It asks before erasing the demo database, files and local tutorial progress.

## Verify

The app opens with tutorial data, a quotation PDF renders, and an e-mail you queue appears as a file in `instance\outbox`.

## Common problems

- **The launcher shows an error and names the logs folder.** Read the files in `logs`.
- **Odd failures with a path containing `%` or `!`, or non-ASCII characters.** Move the extraction folder.
- **The app does not start after copying only the EXE.** Extract the entire ZIP.

For a real installation use [[Install-with-Docker]]. Source: [deploy/windows/README.txt](https://github.com/TradoCraft/TradoCraft/blob/main/deploy/windows/README.txt).
