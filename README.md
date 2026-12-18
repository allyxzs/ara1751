[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

# ARA 1751 — Skateboarding Trick Log

![logo](assets/logo.svg)

**Every attempt on the arc, counted honestly.** Attempts, landings and progression on the halfpipe arc — local and private.

## What it does

- Weekly attempts and landed tricks from sessions, attempts and land rate
- A progression score blending consistency, tier and clean streak
- A trick ladder with estimated land rate per trick and the next focus

## Demo

```console
$ ./bin/ara1751 demo
ollie      tier 1  est. land rate 83%
shove_it   tier 2  est. land rate 69%
kickflip   tier 3  est. land rate 55%
heelflip   tier 3  est. land rate 55%
fs_180     tier 4  est. land rate 41%
tre_flip   tier 5  est. land rate 27%
120 attempts/week | 66 landed/week | land rate 55% | streak 6
progression score 67/100 | focus: kickflip | recommendation: progressing
```

![Screenshot](assets/print.png)

## Chart

![Chart](assets/grafico.svg)

## How to run

Zero dependencies (Rust standard library only). The server binds only to `127.0.0.1:17510`.

```console
./bin/ara1751 demo
./bin/ara1751 log exemplo/tricks.json
./bin/ara1751 grafico assets/grafico.svg
./bin/ara1751 serve   # http://127.0.0.1:17510
make check
```

## API

`GET /api/health` → `{"ok":true,"agente":"ara1751","porta":17510}` · `GET /api/demo` · `POST /api/log` with the example JSON shape.

## Tests

`make check` runs the test suite (core math, API, trilingual UI dictionaries and READMEs), regenerates the chart and diffs it byte for byte, and runs the demo plus the example file.

## Privacy

Local and private: no network calls, no CDN, no telemetry. Your inputs never leave this machine; the language preference is kept in `localStorage`.

## Honest limits

Planning estimates only — not coaching or medical advice. Wear a helmet and pads, check the ramp, and progress within your ability.

## License

MIT © 2026 allyxzs. Part of the ARA family (17xx Sport).
