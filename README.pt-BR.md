<p align="center"><img src="assets/demo.gif" alt="ARA 1575 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1575 logo" width="120"></p>

# ARA 1575 — Guia de Apoio a Refugiados

**Quadro porto-de-boas-vindas para direitos e necessidades de apoio a refugiados: atendidas, em andamento ou abertas — local e privado.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1575/actions/workflows/ci.yml/badge.svg)

## O que faz

O ARA 1575 organiza necessidades de apoio a refugiados (moradia, saúde, língua, educação, assistência jurídica), acompanha cobertura atendida/em andamento/aberta, sinaliza necessidades urgentes abertas e monta próximos passos rumo a serviços oficiais e comunitários.

- Dashboard escuro premium com painel-herói próprio (Quadro porto de boas-vindas), registros clicáveis e barras de prioridade
- Interface trilíngue EN (padrão) / PT / ES com preferência salva
- CLI + API JSON local, demo determinística offline, gráfico gerado pelo próprio código

## Interface

![ARA 1575](assets/print.png)

## Gráfico gerado pelo próprio código

![chart](assets/grafico.svg)

## Como rodar

Sem dependências externas. Só biblioteca padrão. (Rust)

```bash
./bin/ara1575 demo
./bin/ara1575 guide exemplo/needs.json
./bin/ara1575 grafico assets/grafico.svg
./bin/ara1575 serve   # http://127.0.0.1:15750
make check
```

## Demo determinística

```text
ARA 1575 — Refugee Support Guide (demo, 2026-12-18)
- Asylum claim legal aid · legal · level 5/5 · open · evidence 1
- Temporary shelter placement · housing · level 5/5 · in_progress · evidence 2
- Health registration card · health · level 4/5 · met · evidence 3
- School enrollment for children · education · level 4/5 · open · evidence 0
- Work permit guidance · legal · level 4/5 · in_progress · evidence 0
- Portuguese course enrollment · language · level 3/5 · in_progress · evidence 1
6 records · readiness 42% · urgent open 4 · avg level 4.17
```

## Exemplo de entrada

Veja [`exemplo/`](exemplo/) — dados fictícios fixos (data de referência 2026-12-18), totalmente offline. Cada item: `name`, `kind`, `level` (1–5), `status`, `evidence` (nº de evidências/documentos arquivados).

## API local

| Method | Route | Description |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1575","porta":15750}` |
| GET | `/api/demo` | deterministic demo |
| POST | `/api/guide` | analyze `{"items":[...]}` |

## Testes

```bash
make test
make check   # tests + chart byte-for-byte diff + demo + example
```

## Privacidade

Roda só em `127.0.0.1`, offline, sem telemetria, sem CDN e sem nuvem. Seus dados nunca saem da sua máquina. A interface é trilíngue (EN padrão, PT, ES) com preferência salva em `localStorage`.

## Limites honestos

Limites jurídicos honestos: este é um organizador local e guia em linguagem simples, baseado apenas nos dados que você fornece. NÃO é aconselhamento jurídico e não substitui advogado, Defensoria Pública nem órgãos oficiais. Leis, prazos e procedimentos variam por lugar e mudam com o tempo — confirme sempre em fontes oficiais e com profissionais qualificados antes de agir.

## Licença

MIT © 2026 allyxzs. See [LICENSE](LICENSE).
