# WNFlens

Offline, static decoder for Windows WNF state names. Nothing is executed and no Windows API is called.

## Run on Windows (3 steps)

1. Install Rust from https://rustup.rs
2. Open a terminal in this folder and run: `cargo run --release`
3. Click "Load example", or paste any 64-bit WNF state name in hex.

## What it shows

- XOR with the public key, then Version, Lifetime, Data scope, Permanent data bit and Unique sequence
- Registry location for the lifetime
- Name of the state when it is in the built-in list, with its source
- Your own names file: one `NAME,0xHEX` per line

## Sources

- Viala and Ionescu, The Windows Notification Facility, Black Hat USA 2018
- Yarden Shafir, Trail of Bits, 2023
- PwnedC0ffee, WNF Chronicles I
