# PinEntry Rust (macOS Keychain)

Tired of inputting your pin every time you ssh into a service with a Yubikey? Annoyed that `pinentry-tty` it _breaks_ your tmux? Annoyed that
the default setup opens up a GUI prompt that inexplicably takes 1-2s to load and won't always focus your window?

Here's a solution! Securely store your YubiKey pin in the macOS keychain, use your fingerpint and never enter your pin again.

## Installation

```shell
cargo install --git https://github.com/rollo-b2c2/pinentry
```

## Setup

```
$ pinentry-rust install
Pinentry binary: /Users/rollokonig-brock/.cargo/bin/pinentry-rust
YubiKey PIN:
PIN saved.
Updated /Users/rollokonig-brock/.gnupg/gpg-agent.conf
Reloaded gpg-agent.
```
