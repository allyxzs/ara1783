# ARA 1783 — Women in Sport Atlas

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="ARA 1783 logo">

> Portrait medal cards for the women who moved the start line.

## What it does

An atlas of landmark moments by women athletes, from Wilma Rudolph (1960) to Rebeca Andrade (2024). Filter by year range and sport to build a timeline, see which decades changed fastest, and read a one-line note on each milestone — with an editorial impact score for sorting, not ranking greatness.

![print](assets/print.png)

![grafico](assets/grafico.svg)

## Demo (offline, deterministic)

```console
$ ./bin/ara1783 demo
ARA 1783 Portrait medal cards for the women who moved the start line.
Milestones: 12
Span (years): 64
Sports: 7
Avg impact (editorial): 9.2
- 1960 Wilma Rudolph (athletics · 9) — first American woman to win 3 golds at one Games (Rome)
- 1967 Kathrine Switzer (marathon · 9) — ran Boston Marathon despite attempts to remove her
- 1973 Billie Jean King (tennis · 10) — won the Battle of the Sexes; pushed for equal prize money
- 1976 Nadia Comaneci (gymnastics · 10) — first perfect 10 in Olympic gymnastics (Montreal)
- 1984 Joan Benoit (marathon · 8) — won the first Olympic women's marathon (Los Angeles)
- 2012 Claressa Shields (boxing · 8) — Olympic boxing gold at 17 in London, repeated in Rio
- 2016 Simone Biles (gymnastics · 10) — four golds in Rio; redefined difficulty in the sport
- 2016 Katie Ledecky (swimming · 9) — dominant distance freestyle golds in Rio
- 2017 Serena Williams (tennis · 10) — 23rd Grand Slam singles title at the Australian Open
- 2018 Marta (football · 9) — sixth FIFA Best award; all-time World Cup top scorer (17 goals)
- 2021 Allyson Felix (athletics · 9) — 11th Olympic medal in Tokyo, most decorated US track athlete
- 2024 Rebeca Andrade (gymnastics · 9) — floor gold in Paris, Brazil's most decorated Olympian
* Curated selection — impact scores are editorial, for sorting only.
```

## Run it

```console
./bin/ara1783 serve        # http://127.0.0.1:17830
./bin/ara1783 atlas exemplo/atlas.json
./bin/ara1783 grafico assets/grafico.svg
make check
```

Local only: the server binds to `127.0.0.1:17830`. No network calls, no telemetry, no dependencies — Rust standard library only. The web UI is fully trilingual (EN/PT/ES selector, preference saved in your browser, English by default).

## API

`GET /api/health` → `{"ok":true,"agente":"ara1783","porta":17830}` · `GET /api/demo` · `POST /api/atlas` with the example JSON.

## Tests

`make check` runs the test suite (including trilingual UI/README coverage), regenerates the chart and diffs it byte-for-byte, and runs the demo plus the main command on the bundled example.

## Privacy

Everything runs on your machine. Your data never leaves `127.0.0.1`; the only stored preference is the UI language in localStorage.

## Honest limits

Curated, non-exhaustive selection with subjective editorial impact scores; many pioneers are missing and dates/notes are one-line summaries. Not an official hall of fame.

## License

MIT © 2026 allyxzs
