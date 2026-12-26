# doko-dot

Guess the Japanese prefecture from its silhouette as it appears in your terminal, row by row.

## Run

Requires a terminal of at least 66 × 22 characters with 24-bit color.

```sh
cargo run --release
```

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
