# doko-dot

Guess the Japanese prefecture from its silhouette as it appears in your terminal, row by row.

## Run

Requires a terminal of at least 66 × 22 characters with 24-bit color.

```sh
cargo run --release
```

## Rules

- A random prefecture's mainland appears from the top, one cell at a time.
- The shape is complete after 60 seconds.
- Answer once with keys 1–4.
- Score = seconds left, rounded up. A wrong answer or a timeout scores 0.

## Controls

| Key | Action |
| --- | --- |
| Enter | Start / back to the title |
| 1–4 | Answer |
| q / Esc | Quit |

---

Map data: [「国土数値情報（行政区域データ）」（国土交通省）](https://nlftp.mlit.go.jp/ksj/gml/datalist/KsjTmplt-N03-2026.html) を加工して作成
