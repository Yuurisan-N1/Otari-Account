<div align="center">

<img width="100%" alt="header" src="https://capsule-render.vercel.app/api?type=waving&height=210&text=Otari%20Bot&fontAlign=50&fontAlignY=36&fontSize=56&desc=Auto%20Signup%20%7C%20Email%20Verify%20%7C%20API%20Key%20%7C%20Batch%20Create&descAlign=50&descAlignY=58"/>

<img alt="typing" src="https://readme-typing-svg.demolab.com?font=Inter&size=18&duration=3000&pause=650&center=true&vCenter=true&width=900&lines=Auto+Signup+via+Disposable+Inbox;Email+Link+Verification+%7C+No+Captcha;API+Key+Mint+%7C+apikey.txt;Batch+Create+%7C+Probe+%7C+Proxy+Support"/>

<p>
  <img alt="rust" src="https://img.shields.io/badge/Rust-2021-f74c00?logo=rust&logoColor=white"/>
  <img alt="platform" src="https://img.shields.io/badge/Platform-Otari-111111"/>
  <img alt="build" src="https://github.com/Yuurisan-N1/Otari-Account/actions/workflows/build.yml/badge.svg"/>
  <img alt="proxy" src="https://img.shields.io/badge/Proxy-Supported-111111"/>
  <img alt="author" src="https://img.shields.io/badge/by-Yuurisandesu-111111"/>
</p>

<p>
  <b>Otari Bot</b> is an account automation client for Otari.<br/>
  It opens a disposable mailbox on temptami.com, signs up a fresh account, confirms the account through the verification link that arrives in the inbox, signs in, mints an API key, and verifies the key against the gateway before saving it to <code>apikey.txt</code>. Use create mode to register any number of accounts in one run.<br/>
  Built and distributed by <b>Yuurisandesu</b>.
</p>

</div>

---

## Table of Contents

- [Requirements](#requirements)
- [Installation](#installation)
- [Configuration](#configuration)
- [Running the Bot](#running-the-bot)
- [Run Modes](#run-modes)
- [Features](#features)
- [File Structure](#file-structure)
- [Disclaimer](#disclaimer)

---

## Requirements

- Git
- A supported platform: Linux x86_64, Windows x86_64, or macOS Apple Silicon

No compiler or runtime is needed to run the prebuilt binary.

---

## Installation

**Clone the repository:**

```bash
git clone https://github.com/Yuurisan-N1/Otari-Account.git
cd Otari-Account
```

**Download the binary for your platform from the latest release:**

https://github.com/Yuurisan-N1/Otari-Account/releases/latest

| File | Platform | Link |
|---|---|---|
| `otari-bot-linux-x86_64` | Linux x86_64 | [Download](https://github.com/Yuurisan-N1/Otari-Account/releases/latest/download/otari-bot-linux-x86_64) |
| `otari-bot-macos-aarch64` | macOS Apple Silicon | [Download](https://github.com/Yuurisan-N1/Otari-Account/releases/latest/download/otari-bot-macos-aarch64) |
| `otari-bot-windows-x86_64.exe` | Windows x86_64 | [Download](https://github.com/Yuurisan-N1/Otari-Account/releases/latest/download/otari-bot-windows-x86_64.exe) |

Place the downloaded binary in the same folder as `proxy.txt` and `config.json`.

**Linux / macOS, mark executable:**

```bash
chmod +x otari-bot-linux-x86_64
```

---

## Configuration

### 1. Proxy (proxy.txt)

Fill `proxy.txt` with proxies, one per line (optional, leave empty to connect directly):

```
http://user:pass@host:port
socks5://user:pass@host:port
```

Proxies are assigned to accounts by index. Credentials are masked before logging.

### 2. Bot Settings (config.json)

`sleep_seconds` controls how many seconds the bot waits between cycles. The value is clamped between 60 and 86400 seconds. The default is 3600 (one hour). If `config.json` is missing it is created automatically.

---

## Running the Bot

Make `run.sh` executable first (Linux / macOS):

```bash
chmod +x run.sh
```

Then choose a mode:

```bash
./run.sh run          # one account and one key per cycle, repeating forever with sleep between
./run.sh build        # build from source (requires full Rust toolchain)
./run.sh bg           # run in background, logs to otari-bot.log
./run.sh screen       # run in a detached screen session
./run.sh stop         # stop the background or screen session
./run.sh probe        # send one sign in attempt with a fictional identity, nothing is created
./run.sh selftest     # offline checks, no network
```

For background mode, tail the log anytime:

```bash
tail -f otari-bot.log
```

For screen mode, attach anytime:

```bash
screen -r otari-bot
```

Press `Ctrl+C` once to stop the bot cleanly when running in foreground.

### Manual run with a batch count

```bash
# Linux / macOS
./otari-bot-linux-x86_64 create 10

# Windows
.\otari-bot-windows-x86_64.exe create 10
```

`create <n>` and `enroll <n>` are the same command. The count has to be between 1 and 500.

---

## Run Modes

| Mode | Command | Description |
|---|---|---|
| run | `./run.sh run` | One account and one key per cycle, repeating forever with sleep between |
| create | `otari-bot-linux-x86_64 create <n>` | Mint n keys one after another, then stop |
| enroll | `otari-bot-linux-x86_64 enroll <n>` | Same as create |
| check | `otari-bot-linux-x86_64 check` | Report how many keys and proxies the setup currently holds |
| probe | `./run.sh probe` | Send one sign in attempt with a fictional identity, nothing is created |
| selftest | `./run.sh selftest` | Offline checks, no network |
| bg | `./run.sh bg` | Same as run but in background with log file |
| screen | `./run.sh screen` | Same as run in a detached screen session |
| stop | `./run.sh stop` | Stop background or screen session |
| build | `./run.sh build` | Build from source (requires full Rust toolchain) |

---

## Features

### Account Signup
A fresh account is registered with a disposable mailbox and a randomly generated password that always carries an uppercase letter, a lowercase letter, and a digit.

### Disposable Mailbox
Every account is signed up with a mailbox created on the specifically. If the inbox service ever hands out an address on a different domain, the bot requests a new mailbox instead of registering with it.

### Email Link Verification
No captcha and no OTP code are involved. The bot polls the disposable inbox for the verification email and extracts the confirmation link token from it, then submits that token to confirm the account automatically.

### API Key Mint and Live Verification
Once signed in, the bot mints an API key under the account. Before the key is saved anywhere, it is used to call the plan endpoint live; only a key that gets a successful answer from the gateway is appended to `apikey.txt`. A key that fails this check is never written.

### Batch Create
Running `create <n>` or `enroll <n>` mints up to 500 keys one after another in the same run, with a short pause between attempts, and stops once the target count is reached. A failed attempt is logged and retried on the next pass without lowering the target.

### Probe Mode
Probe sends a single sign in request using a fictional, made up email and password, and reports whether the endpoint answers the way a normal guest attempt should. Nothing is created or written during probe.

### Session Record
Every minted account's mailbox, password, user id, organization id, key, and device fingerprint are saved to `session.json` for reference.

### Proxy Support
Proxies are loaded from `proxy.txt` and assigned to accounts by position. Running without proxies is fully supported.

### Auto Countdown
After each cycle completes the bot shows a live countdown until the next cycle starts.

---

## File Structure

```text
Otari-Account/
├── .github/
│   └── workflows/
│       └── build.yml                    # CI (not triggered, three gitignored source files break the build)
├── assets/
│   ├── icon.ico                         # Windows binary icon
│   └── icon.png                         # App icon
├── src/
│   ├── cli/
│   │   ├── dispatch.rs                  # CLI command router: run, create, enroll, probe, selftest, check
│   │   ├── mod.rs
│   │   ├── probe.rs                     # Probe mode: fictional sign in attempt and status report
│   │   └── selftest.rs                  # Offline self-test checks
│   ├── gauge/
│   │   ├── boot.rs                      # Startup reachability check
│   │   ├── mod.rs
│   │   └── probe.rs                     # Live key verification against the plan endpoint
│   ├── hatch/
│   │   ├── begin.rs                     # Signup, email verify, and login request builders
│   │   ├── jar/
│   │   │   ├── imprint.rs               # Device fingerprint builder
│   │   │   ├── mod.rs
│   │   │   └── session.rs               # session.json row model, read, and append
│   │   ├── key.rs                       # Random password generator
│   │   └── mod.rs
│   ├── keyring/
│   │   ├── mint.rs                      # API key creation request
│   │   └── mod.rs
│   ├── maildrop/
│   │   ├── mod.rs                       # Mailbox allotment on temptami.com
│   │   ├── parse/
│   │   │   ├── mod.rs
│   │   │   └── token.rs                 # Verification link token extractor
│   │   └── watch.rs                     # Inbox poller (distributed separately)
│   ├── net/
│   │   ├── client.rs                    # HTTP client with cookie jar (distributed separately)
│   │   ├── endpoint.rs                  # API endpoint path constants
│   │   ├── mod.rs
│   │   └── proxy.rs                     # Proxy loader, picker, and masked display
│   ├── pipe/
│   │   ├── exit/
│   │   │   ├── mod.rs
│   │   │   └── rotate.rs                # Exit identity rotation helper
│   │   └── mod.rs
│   ├── run/
│   │   ├── cycle.rs                     # Run loop and batch create loop, per-account pipeline
│   │   └── mod.rs
│   ├── support/
│   │   ├── banner.rs                    # ASCII banner and terminal title
│   │   ├── cfg/
│   │   │   ├── loader.rs                # Setup loader: config, proxy list, key appender
│   │   │   ├── mod.rs
│   │   │   └── schema.rs                # Config schema, sleep setting, and validation
│   │   ├── consts/
│   │   │   ├── app.rs                   # File names, key name, and retry constants
│   │   │   ├── mod.rs
│   │   │   └── net.rs                   # Base URL and default timezone (distributed separately)
│   │   ├── error.rs                     # Error types, result alias, and refusal message reader
│   │   ├── log/
│   │   │   ├── format.rs                # Colored log helpers, countdown, and masking
│   │   │   ├── init.rs                  # Signal handler setup
│   │   │   └── mod.rs
│   │   └── mod.rs
│   └── main.rs                          # Entry point and mode dispatch
├── .gitignore
├── build.rs                             # Build script: embeds icon into Windows binary
├── Cargo.lock
├── Cargo.toml                           # Project manifest and dependencies
├── config.json                          # Sleep duration setting
├── HOWTO.txt                            # Quick start guide
├── LICENSE                              # License file
├── Makefile                             # make targets: build, release, run, start, clean, size
├── proxy.txt                            # Proxy list (optional)
├── README.md                            # This file
├── run.sh                               # Run helper: build, run, probe, selftest, bg, screen, stop
├── apikey.txt                           # Collected API keys, one per line (auto-generated)
└── session.json                         # Account mailbox, password, and key cache (auto-generated)
```

---

## Disclaimer

This tool is built for educational and technical exploration purposes. Use it wisely and at your own responsibility.

---

<div align="center">
<img width="100%" alt="footer" src="https://capsule-render.vercel.app/api?type=waving&height=120&section=footer"/>
</div>