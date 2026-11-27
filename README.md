# Distributed File Transfer Protocol - Rust Implementation

This repository contains a reference implementation of DFTP, written as a Rust library (in [dftp](./dftp/)).
It also contains `dget`, a CLI application for interacting with DFTP, through the library, written in Rust (in [dget](./dget/)).

## Development

This project requires an installed Rust toolchain (e.g. installed with [Rustup](https://rustup.rs/)).
It is set up as a Cargo workspace (see [Cargo.toml](./Cargo.toml)).

## dget on macOS <!-- maybe also on FreeBSD -->

macOS limits the size of UDP packets to $9216$ bytes.
To change this, run the following in a terminal:

```sh
sudo sysctl -w net.inet.udp.maxdgram=65535
```
