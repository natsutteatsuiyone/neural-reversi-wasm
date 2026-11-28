# neural-reversi-wasm

Browser-based Reversi AI for [neural-reversi.net](https://neural-reversi.net/).

## Requirements

- [Rust](https://www.rust-lang.org/) (`rustup target add wasm32-unknown-unknown`) + [wasm-pack](https://rustwasm.github.io/wasm-pack/)
- [Bun](https://bun.sh/)
- `clang` (for `zstd`)
- The `eval_wasm-*.zst` weight file referenced in `src/eval.rs`, placed at the repo root ([releases](https://github.com/natsutteatsuiyone/neural-reversi-weights/releases))

## Usage

```bash
bun install
bun run dev        # dev server (http://127.0.0.1:8080)
bun run build      # production build (dist/)
bun run verify     # lint, format check, cargo test
bun run test:wasm  # WASM SIMD tests (Node.js)
bun run test:e2e   # Playwright E2E tests
```

See `package.json` for benchmark and data generation scripts (`bench:endgame`, `bench:network`, `probcut`).

## License

GPL-3.0-or-later
