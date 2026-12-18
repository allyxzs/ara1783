# ARA 1783 — Atlas de las Mujeres en el Deporte

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="ARA 1783 logo">

> Tarjetas-medalla de las mujeres que movieron la línea de salida.

## Qué hace

Un atlas de momentos emblemáticos de deportistas mujeres, de Wilma Rudolph (1960) a Rebeca Andrade (2024). Filtra por periodo y deporte para armar una línea de tiempo, mira qué décadas cambiaron más rápido y lee una nota breve de cada hito, con una puntuación editorial de impacto para ordenar, no para clasificar grandeza.

![print](assets/print.png)

![grafico](assets/grafico.svg)

## Demo (sin conexión, determinista)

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

## Cómo ejecutarlo

```console
./bin/ara1783 serve        # http://127.0.0.1:17830
./bin/ara1783 atlas exemplo/atlas.json
./bin/ara1783 grafico assets/grafico.svg
make check
```

Solo local: el servidor escucha en `127.0.0.1:17830`. Sin red, sin telemetría, sin dependencias: solo biblioteca estándar de Rust. La interfaz web es trilingüe completa (selector EN/PT/ES, preferencia guardada en el navegador, inglés por defecto).

## API

`GET /api/health` → `{"ok":true,"agente":"ara1783","porta":17830}` · `GET /api/demo` · `POST /api/atlas` with the example JSON.

## Pruebas

`make check` ejecuta las pruebas (incluida la cobertura trilingüe de UI/READMEs), regenera el gráfico y lo compara byte a byte, y ejecuta la demo más el comando principal con el ejemplo incluido.

## Privacidad

Todo corre en tu máquina. Tus datos nunca salen de `127.0.0.1`; la única preferencia guardada es el idioma de la interfaz en localStorage.

## Límites honestos

Selección curada y no exhaustiva, con puntuaciones editoriales subjetivas de impacto; faltan muchas pioneras y las fechas/notas son resúmenes de una línea. No es un salón de la fama oficial.

## Licencia

MIT © 2026 allyxzs
