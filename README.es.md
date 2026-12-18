[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

# ARA 1751 — Registro de Trucos de Skate

![logo](assets/logo.svg)

**Cada intento en el arco, contado con honestidad.** Intentos, aterrizajes y progresión en el arco del halfpipe — local y privado.

## Qué hace

- Intentos semanales y trucos aterrizados desde sesiones, intentos y tasa de acierto
- Un índice de progresión que mezcla consistencia, nivel y racha limpia
- Una escalera de trucos con acierto estimado por truco y el próximo foco

## Demostración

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

![Captura de pantalla](assets/print.png)

## Gráfico

![Gráfico](assets/grafico.svg)

## Cómo ejecutar

Cero dependencias (solo biblioteca estándar de Rust). El servidor escucha solo en `127.0.0.1:17510`.

```console
./bin/ara1751 demo
./bin/ara1751 log exemplo/tricks.json
./bin/ara1751 grafico assets/grafico.svg
./bin/ara1751 serve   # http://127.0.0.1:17510
make check
```

## API

`GET /api/health` → `{"ok":true,"agente":"ara1751","porta":17510}` · `GET /api/demo` · `POST /api/log` con el formato JSON del ejemplo.

## Pruebas

`make check` ejecuta la suite de pruebas (núcleo, API, diccionarios trilingües de la interfaz y READMEs), regenera el gráfico y lo compara byte a byte, y ejecuta la demo y el archivo de ejemplo.

## Privacidad

Local y privado: sin llamadas de red, sin CDN, sin telemetría. Tus entradas nunca salen de esta máquina; la preferencia de idioma queda en `localStorage`.

## Límites honestos

Solo estimaciones de planificación — no es orientación técnica ni médica. Usa casco y protecciones, revisa la rampa y progresa dentro de tu capacidad.

## Licencia

MIT © 2026 allyxzs. Parte de la familia ARA (17xx Deporte).
