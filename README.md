<p align="center"><img width="106" height="106" alt="logo" src="https://github.com/user-attachments/assets/afdc1c5b-8d18-4490-9973-5ec6f5c47e43" /></p>

# WNFlens v1

Offline, static decoder for Windows WNF state names. Nothing is executed and no Windows API is called. Written in Rust with egui, with a dark purple and coral neon look, a left side rail and animated drifting particles.

**Demo video:** 

https://github.com/user-attachments/assets/7b2f0a46-b9a9-481e-b5f7-623b982cbc1c





## Changelog

### v1 (1.0.0), final release
- New interface: deep purple-black background, coral neon accent, rounded glass-style cards, left side rail instead of the top tab bar, about 70 animated twinkling particles in the background.
- Bit view colors retuned to the new palette.
- Version label "v1" shown in the app.
- Includes the 10 features prepared as batch 26 (v101 to v110).
- Earlier work: batches up to v100 (see the feature list below).

Offline, static decoder for Windows WNF state names. Nothing is executed and no Windows API is called.

## Run on Windows (3 steps)

1. Install Rust from https://rustup.rs
2. Open a terminal in this folder and run: `cargo run --release`
3. Open the Decoder tab, click "Load example", or paste a WNF state name: hex, WinDbg style with a backtick, or 8 bytes as seen in memory.

## Tabs

- Decoder: XOR with the public key, 64-bit colored view, Version, Lifetime, Data scope, Permanent bit, Unique, registry location including the ControlSet001 and ControlSet002 variants, the 8 bytes as they sit in memory (little-endian), known name with source, personal notes
- Builder: build a state name from its fields
- Batch: paste many names, see a table, click any row to decode it, remove duplicates, see how many tokens were ignored, export CSV and statistics
- Known names: searchable list, every name has its source (12 names from published research). Save everything as an editable names file and load it back, or add a new name from the interface
- Hive: open a copied SYSTEM or SOFTWARE hive file, show hive info, list the WNF Notifications values, filter values, see the data as a hex dump, export CSV, decode 16-digit hex value names, compare with a second hive copy (added, removed, changed), save the 16-hex value names as a names file you can load in Known names, save any value's data to a .bin file. The file is only read.
- Browser: walk any key of the opened hive, see values and data readings. Reads big values and all common value types. Search box finds keys by any part of their path across the whole hive; click a result to jump to it
- Scan: find WNF state names inside any file (read as bytes, never run). Exact matches to known names plus well-known-style candidates, hex view around each hit, copy or save the hit list (wnflens_scan_hits.txt), send the hits to the Batch tab, filter to known names only, scan a whole folder (up to 200 files, 32 MB each), drop a file on the window while on this tab to scan it. The summary line shows known versus candidate counts and the scan time. Group repeated values with counts, save candidate names as a names file, save a Markdown scan report, and search for any byte pattern in hex inside the scanned file
- Compare: two names side by side, differences highlighted, plus a 64-bit view where the differing bits light up
- Data: paste state data bytes in hex, see possible readings (integers, FILETIME, GUID, text). No meaning is guessed. Make bytes from a number or text (u32, u64, ASCII, UTF-16LE)
- Guide: short plain explanation of WNF, lifetimes, scopes and the registry paths Windows uses
- Online: off by default. When enabled, downloads a text list of NAME,0xHEX lines (read-only GET). Nothing you analyze is uploaded.

## Notes

- On Windows the Hive and names fields have a Browse button
- You can drop a registry hive, a names file or a text file of state names onto the window
- Copy or save a Markdown report of any decoded name, or a Markdown table from Batch
- Zoom, last tab, recent names, the decoder input, the batch text, the comparison pair and the scan options are remembered in wnflens_settings.txt
- A- and A+ change the interface size
- Your own names file: one `NAME,0xHEX` per line
- Notes and downloaded names are saved next to where you run the program

## Sources

- Viala and Ionescu, The Windows Notification Facility, Black Hat USA 2018
- Yarden Shafir, Trail of Bits, Introducing WNF Code Integrity, 2023
- PwnedC0ffee, WNF Chronicles I





