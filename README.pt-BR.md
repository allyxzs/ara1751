[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

# ARA 1751 — Registro de Manobras de Skate

![logo](assets/logo.svg)

**Cada tentativa no arco, contada com honestidade.** Tentativas, acertos e progressão no arco do halfpipe — local e privado.

## O que faz

- Tentativas semanais e manobras acertadas a partir de sessões, tentativas e taxa de acerto
- Um índice de progressão que mistura consistência, nível e sequência limpa
- Uma escada de manobras com acerto estimado por manobra e o próximo foco

## Demonstração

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

![Captura de tela](assets/print.png)

## Gráfico

![Gráfico](assets/grafico.svg)

## Como rodar

Zero dependências (só biblioteca padrão de Rust). O servidor escuta só em `127.0.0.1:17510`.

```console
./bin/ara1751 demo
./bin/ara1751 log exemplo/tricks.json
./bin/ara1751 grafico assets/grafico.svg
./bin/ara1751 serve   # http://127.0.0.1:17510
make check
```

## API

`GET /api/health` → `{"ok":true,"agente":"ara1751","porta":17510}` · `GET /api/demo` · `POST /api/log` com o formato JSON do exemplo.

## Testes

`make check` roda a suíte de testes (núcleo, API, dicionários trilíngues da interface e READMEs), regenera o gráfico e compara byte a byte, e executa a demo e o arquivo de exemplo.

## Privacidade

Local e privado: sem chamadas de rede, sem CDN, sem telemetria. Suas entradas nunca saem desta máquina; a preferência de idioma fica no `localStorage`.

## Limites honestos

Apenas estimativas de planejamento — não é orientação técnica nem médica. Use capacete e proteções, confira a rampa e progrida dentro da sua capacidade.

## Licença

MIT © 2026 allyxzs. Parte da família ARA (17xx Esporte).
