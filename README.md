# doko-dot

Guess the Japanese prefecture from its silhouette as it appears in your terminal, row by row.

## Play the game

Use a terminal with 24-bit color and at least 66 columns and 22 rows.

### Download a binary

Starting with 0.3.0, choose an archive from [GitHub Releases](https://github.com/Geo-Jagaimo/doko-dot/releases).
Look for the filename ending that matches your computer. The maps are included.
You do not need Rust to run a binary.

| Platform | Filename ending |
| --- | --- |
| macOS, Apple silicon | `aarch64-apple-darwin.tar.gz` |
| macOS, Intel | `x86_64-apple-darwin.tar.gz` |
| Linux, x86-64 (built on Ubuntu 24.04) | `x86_64-unknown-linux-gnu.tar.gz` |
| Windows, x64 | `x86_64-pc-windows-msvc.zip` |

To check the download, compare the SHA-256 hash of the archive with its entry
in `SHA256SUMS` on the same release. Replace `FILE` with the archive filename.
Use `shasum -a 256 FILE` on macOS, `sha256sum FILE` on Linux, or
`Get-FileHash FILE -Algorithm SHA256` in PowerShell.

Extract the archive and open a terminal in the folder containing the executable.
Run `./doko-dot` on macOS or Linux, or `.\doko-dot.exe` in PowerShell.
The binaries are unsigned. If your system blocks a download, you can build from source.

### Build from source

Install [Rust using rustup](https://rustup.rs/), then run this command from the
repository root. The project selects its Rust toolchain via `rust-toolchain.toml`.

```sh
cargo run --release
```

### Terminal size

The map uses a 30 × 15 grid. The border adjusts to look square using the
terminal’s reported cell dimensions. When pixel dimensions are unavailable,
the game assumes cells are twice as tall as they are wide. The exact shape
depends on the font and the space available.

The game stays centered when you resize the terminal. If the terminal shrinks
below 66 × 22, the timer pauses and only quit keys work. Enlarge the terminal
to resume.

## Rules

- A random prefecture's mainland appears from the top, one cell at a time.
- Press `1`–`4` before the 60-second timer expires. Only your first answer counts.
- For a correct answer, your score is the number of seconds left, rounded up.
  For example, you earn 3 points with 2.3 seconds left.
- A wrong answer or a timeout scores 0.
- The round ends as soon as you answer or time runs out. The game then shows
  the full silhouette and the correct answer.

## Controls

- Press `Enter` on the title screen to start or on the results screen to return to the title.
- Press `1`–`4` to choose an answer.
- Press `q` or `Esc` to quit, even when the game is paused.

## Editing the maps

Each file in `data/shapes/` represents one prefecture. Use `#` for land and
`.` for sea. Keep all rows the same width, include at least one land cell,
and stay within **30 columns × 15 rows**.

The maps are embedded at compile time. Run `cargo run --release` after editing
them. If a map exceeds the limit, the game reports the file name and dimensions
at startup and exits.

---

Map data: [「国土数値情報（行政区域データ）」（国土交通省）](https://nlftp.mlit.go.jp/ksj/gml/datalist/KsjTmplt-N03-2026.html) を加工して作成
