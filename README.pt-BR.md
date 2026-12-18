# ARA 1783 — Atlas das Mulheres no Esporte

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="ARA 1783 logo">

> Cartões-medalha das mulheres que moveram a linha de largada.

## O que faz

Um atlas de momentos marcantes de atletas mulheres, de Wilma Rudolph (1960) a Rebeca Andrade (2024). Filtre por período e modalidade para montar uma linha do tempo, veja quais décadas mudaram mais rápido e leia uma nota curta de cada marco — com pontuação editorial de impacto para ordenar, não para ranquear grandeza.

![print](assets/print.png)

![grafico](assets/grafico.svg)

## Demo (offline, determinística)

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

## Como rodar

```console
./bin/ara1783 serve        # http://127.0.0.1:17830
./bin/ara1783 atlas exemplo/atlas.json
./bin/ara1783 grafico assets/grafico.svg
make check
```

Só local: o servidor escuta em `127.0.0.1:17830`. Sem rede, sem telemetria, sem dependências — só biblioteca padrão de Rust. A interface web é trilíngue completa (seletor EN/PT/ES, preferência salva no navegador, inglês padrão).

## API

`GET /api/health` → `{"ok":true,"agente":"ara1783","porta":17830}` · `GET /api/demo` · `POST /api/atlas` with the example JSON.

## Testes

`make check` roda os testes (incluindo cobertura trilíngue de UI/READMEs), regenera o gráfico e compara byte a byte, e roda a demo mais o comando principal no exemplo incluído.

## Privacidade

Tudo roda na sua máquina. Seus dados nunca saem de `127.0.0.1`; a única preferência guardada é o idioma da interface no localStorage.

## Limites honestos

Seleção curada e não exaustiva, com pontuações editoriais subjetivas de impacto; muitas pioneiras ficam fora e datas/notas são resumos de uma linha. Não é um hall da fama oficial.

## Licença

MIT © 2026 allyxzs
