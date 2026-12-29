# REPRODUCIBLE.md — Воспроизводимые сборки UltraFasterCoin

**Версия:** 0.1 (Stage 0)
**Дата:** 2026-12-13
**Источник:** `analytics/ARCHITECT.md` §3.17, §5 (инвариант #14), §6 (вектор 28);
`analytics/ROADMAP.md` (Этап 0); `analytics/prompt-stage0.md` P0-08;
`analytics/BACKLOG.md` (UFC-017).

Документ описывает фактическое состояние на Stage 0: release CI собирает
детерминированный Linux-артефакт, подписывает его keyless-подписью cosign и
выпускает SLSA provenance через reusable workflow. SLSA Level 3 — цель Stage 9
(UFC-159), здесь она не заявлена.

## Что делает `.github/workflows/release.yml`

Workflow запускается на каждый push в любую ветку и при push тега `v*`.
При push в ветку job `tag` создаёт уникальный тег
`v0.2.0-push.<run_number>.<run_attempt>-g<short_sha>` (база — последняя
релизная версия в `CHANGELOG.md`) и публикует prerelease-релиз с тем же
именем; при ручном теге `v*` или повторном запуске существующий тег и релиз
переиспользуются. Тег пушится от имени `GITHUB_TOKEN`, поэтому не порождает
новый запуск workflow.

Jobs:

| Job | Действие | Результат |
|-----|----------|-----------|
| `tag` | создание (или переиспользование) тега и релиза для текущего push | тег `v...` и prerelease с тем же именем |
| `build` | `cargo build --locked --release` на `ubuntu-26.04`, тулчейн из `rust-toolchain.toml`, фиксированный `SOURCE_DATE_EPOCH` | `ufc-node-x86_64-unknown-linux-gnu`, `SHA256SUMS.txt` |
| `repro-check` | две чистые сборки (`cargo clean` между ними), сравнение SHA256 | fail при расхождении хэшей |
| `sign` | `cosign sign-blob --yes --bundle` через GitHub OIDC, без секретов в репозитории | `ufc-node-x86_64-unknown-linux-gnu.sigstore.json` |
| `provenance` | `slsa-framework/slsa-github-generator/.github/workflows/generator_generic_slsa3.yml@v2.1.0`, загрузка в релиз через `upload-tag-name` | `ufc-node.intoto.jsonl` |
| `verify` | `sha256sum -c`, `cosign verify-blob`, `slsa-verifier verify-artifact`, затем публикация ассетов релиза | зелёный job = dry-run успешен |

Права минимальны: `tag` — `contents: write`, `build`/`repro-check` —
`contents: read`, `sign` — `id-token: write`, `provenance` — `actions: read`,
`contents: write`, `id-token: write`, `verify` — `contents: write`. Секреты в
репозитории не используются (инвариант #15): подпись keyless через GitHub OIDC.

`SOURCE_DATE_EPOCH` зафиксирован как `1700000000`.
**TODO(ADR-0025):** зафиксировать каноническую среду сборки (значение эпохи,
список таргетов, политику обновления тулчейна) отдельным ADR.

## Честная оговорка о детерминизме

Byte-идентичность гарантируется только в рамках одной среды: **ОС + target
triple + версия тулчейна + `--locked` + флаги сборки**. Хэш Linux-артефакта из
CI не обязан совпадать со сборкой на Windows или macOS. `rustc` напрямую не
потребляет `SOURCE_DATE_EPOCH` (в отличие от инструментов GNU); переменная
зафиксирована для совместимости со средой сборки, а детерминизм здесь дают
закреплённый `1.97.1` из `rust-toolchain.toml`, `--locked` (Cargo.lock в репо)
и отсутствие отладочной информации в release-профиле. На MSVC дополнительно
нужен `-C link-arg=/Brepro`: без него `link.exe` вписывает в PE timestamp и
GUID, и две чистые сборки дают разные хэши (проверено 2026-12-13). Флаг
MSVC-специфичен, поэтому в Linux-релиз он не добавляется. Кросс-платформенная
идентичность и SLSA L3 — вне объёма Stage 0.

## Локальная проверка «сборка дважды»

### Linux (та же среда, что в CI)

```bash
export SOURCE_DATE_EPOCH=1700000000
cargo clean && cargo build --locked --release
sha256sum target/release/ufc-node > /tmp/ufc-hash-1
cargo clean && cargo build --locked --release
sha256sum target/release/ufc-node > /tmp/ufc-hash-2
cmp /tmp/ufc-hash-1 /tmp/ufc-hash-2
```

### Windows (PowerShell, target `x86_64-pc-windows-msvc`)

```powershell
$env:SOURCE_DATE_EPOCH = '1700000000'
$env:RUSTFLAGS = '-C link-arg=/Brepro'
cargo clean; cargo build --locked --release
$h1 = (Get-FileHash 'target\release\ufc-node.exe' -Algorithm SHA256).Hash
cargo clean; cargo build --locked --release
$h2 = (Get-FileHash 'target\release\ufc-node.exe' -Algorithm SHA256).Hash
if ($h1 -ne $h2) { throw "builds differ: $h1 vs $h2" }
$h1
```

В CI эта проверка автоматизирована job `repro-check`.

## Проверка подписи и provenance

Скачать артефакты прошедшего run'а (`RUN_ID` — из URL run'а):

```bash
gh run download RUN_ID --repo Reider85/UltraFasterCoin --name ufc-node-build -D dist
gh run download RUN_ID --repo Reider85/UltraFasterCoin --name ufc-node-signature -D dist
gh run download RUN_ID --repo Reider85/UltraFasterCoin --name ufc-node.intoto.jsonl -D dist
cd dist
sha256sum -c SHA256SUMS.txt
cosign verify-blob \
  --bundle ufc-node-x86_64-unknown-linux-gnu.sigstore.json \
  --certificate-oidc-issuer https://token.actions.githubusercontent.com \
  --certificate-identity-regexp '^https://github\.com/Reider85/UltraFasterCoin/\.github/workflows/release\.yml@refs/(heads/.+|tags/v.+)$' \
  ufc-node-x86_64-unknown-linux-gnu
```

Для сборки по push в ветку provenance содержит `github_ref_type=branch`,
поэтому `slsa-verifier` вызывается с `--source-branch`:

```bash
slsa-verifier verify-artifact \
  ufc-node-x86_64-unknown-linux-gnu \
  --provenance-path ufc-node.intoto.jsonl \
  --source-uri github.com/Reider85/UltraFasterCoin \
  --source-branch main
```

Для релиза, запущенного вручную по тегу `v*`, используется `--source-tag <тег>`
(например, `--source-tag v0.1.0-p0-08-dryrun`). Флаг выбора формируется в job
`verify` по значению `GITHUB_REF`.

`cosign` — v3.1.5 (устанавливается через `sigstore/cosign-installer@v4.1.4`);
в v3 подпись blob'а хранится в Sigstore bundle (`.sigstore.json`), а не в паре
`.sig`/`.pem`. `slsa-verifier` — v2.7.0 (устанавливается через
`slsa-framework/slsa-verifier/actions/installer@v2.7.0`). Те же команды
выполняет job `verify` в CI — это и есть проверка dry-run.

## Результат dry-run (P0-08)

Прогон выполнен 2026-12-13 на теге `v0.1.0-p0-08-dryrun` (коммит `77c1966`):
[CI run 49091415024](https://github.com/Reider85/UltraFasterCoin/actions/runs/49091415024)
— `success`, все jobs зелёные. Ассеты:
[release v0.1.0-p0-08-dryrun](https://github.com/Reider85/UltraFasterCoin/releases/tag/v0.1.0-p0-08-dryrun)
(бинарник, `SHA256SUMS.txt`, `.sigstore.json`, `ufc-node.intoto.jsonl`).

| Проверка | Статус | Доказательство |
|----------|--------|----------------|
| Release workflow на тесте-теге | OK | run 49091415024, conclusion `success` |
| Две сборки байт-идентичны (Linux, CI) | OK | job `repro-check`: `Byte-identical: 5997970a52089193d6cbd69dc8ff56099b76a8d593840edc09afa5e7ec155135` |
| Две сборки байт-идентичны (Windows, `/Brepro`) | OK | `A90B3BDA8FFAC964B40E35D477C3AAF3FC7308E58B81E121C58E11B71CDA2761` (без `/Brepro` хэши различаются) |
| `sha256sum -c SHA256SUMS.txt` | OK | job `verify`: `ufc-node-x86_64-unknown-linux-gnu: OK` |
| `cosign verify-blob` | OK | job `verify`: `Verified OK` (keyless, GitHub OIDC) |
| `slsa-verifier verify-artifact` | OK | job `verify`: `PASSED: Verified SLSA provenance` |
| SHA256 артефакта | OK | `5997970a52089193d6cbd69dc8ff56099b76a8d593840edc09afa5e7ec155135` |

Известное не-блокирующее предупреждение раннеров: GitHub принудительно
выполняет actions с Node.js 20 на Node.js 24 (`actions/checkout@v4`,
`actions/upload-artifact@v4`, actions SLSA-генератора). На результат проверки
не влияет; обновление action-пинов — отдельная задача.
