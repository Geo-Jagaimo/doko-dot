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
- The shape is complete after 60 seconds.
- Answer once with keys 1–4.
- Score = seconds left, rounded up. A wrong answer or a timeout scores 0.

## Controls

- `Enter`: start / back to the title
- `1`–`4`: answer
- `q` / `Esc`: quit

---

Map data: [「国土数値情報（行政区域データ）」（国土交通省）](https://nlftp.mlit.go.jp/ksj/gml/datalist/KsjTmplt-N03-2026.html) を加工して作成
