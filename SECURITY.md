# Security policy

## Supported versions

Only the latest release of CW-KBD-01 gets security fixes.

## Reporting a vulnerability

Report it privately: open the repository's **Security** tab and choose **Report a vulnerability**. Do not open a public issue for a security problem.

Please include:
- the version, from **About CW-KBD-01** in the tray menu;
- your operating system and its version;
- the steps that show the problem.

You will get a reply within 7 days. A fix and an advisory follow once the problem is confirmed.

## What is in scope

CW-KBD-01 reads every key press on the machine, so reports about these matter most:
- a key, its timing or typed text leaving the input thread, or reaching a file, a log or the network;
- sound from a password field or other secure input;
- a cartridge folder that can make the app read or run anything outside its own bundle;
- an installer or update that can be swapped or tampered with.

How the app handles input today is described in [docs/release/privacy.md](docs/release/privacy.md).
