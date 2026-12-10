# ADR-0024: Bug bounty — scope, severities, SLA (Immunefi)

- **Статус:** Accepted (design) — с day-1 (bug bounty), расширение Stage 9
- **Дата:** 2026-12-10
- **Реализация:** с Stage 0 (`docs/security/BOUNTY.md`), Immunefi-платформа с
  Stage 9
- **Связи:** ARCHITECT.md §3.17, §6; ROADMAP Этап 0/9; инварианты 14, 30;
  UFC-149, UFC-155; ADR-0023 (аудит — complement)

## Контекст

Security-first принцип ARCHITECT требует bug bounty с day-1: исправление
уязвимости до эксплуатации дешевле любого инцидента. К mainnet surface
расширяется: консенсус, шардирование, rollup-мост, каналы, agent-слой.
Нужны: scope (что оплачивается), таблица severities/вознаграждений, SLA
реагирования, правила safe harbor.

## Решение

**Bounty программа с трёх-уровневым scope.**

**Scope (что в программе):**
- consensus layer: equivocation, certificate forgery, commit-rule обход,
  leader selection подмена, слэшинг-байпас;
- sharding: receipt duplication/loss (обход exactly-once), hidden-shard,
  resharding-искажение;
- rollup/channels: invalid proof acceptance (обход инварианта 17), bridge
  double-withdraw, channel double-close/stale-state (инварианты 19/20);
- agents/api: key isolation обход (инвариант 24), MCP determinism/подпись
  (инвариант 23), ACP replay/double-settle (инвариант 25/26);
- infrastructure: framing/OOM (инвариант 8), rate-limit bypass (инвариант 9),
  genesis подмена (инвариант 10), reproducible builds divergence (инвариант
  14).

**Вне scope:** DoS физической инфраструктуры, социальная инженерия, спам
без нарушения протокола, атаки на testnet-фукцет квоты.

**Severities/вознаграждение:** Critical (consensus break / funds loss) —
топ-диапазон программы; High; Medium; Low — таблица публикуется в
`BOUNTY.md` с фикс. диапазонами в USD. **SLA < 48h** первый ответ;
triage-время привязано к severity.

**Safe harbor:** добросовестное исследование без риска средств — не преследуется;
запрет публичного disclosure до фикса (coordinated disclosure).

**Каналы:** с Stage 0 — приватные security-reports (SECURITY.md, e-mail);
с Stage 9 — Immunefi (SLA <48h, UFC-155).

## Альтернативы

**Только аудит-фирма (ADR-0023) без bounty — отклонено.** Аудит — разовое
движимое покрытие; bounty — непрерывный источник находок, мотивирующий
внешних исследователей следить за каждым релизом.

**Только внутренние security-каналы навсегда — отклонено.** Без публичной
программы с таблицей выплат внешние исследователи не инвестируют время;
Immunefi даёт платёжную инфраструктуру и репутацию платформы.

**Неограниченный scope (включая Web-UI/faucet) с day-1 — отклонено.**
Распыляет триаж; Web-приложения (faucet/console) входят отдельным low-priority
контуром после Stage 5.

## Последствия

Позитивные:
- непрерывный внешний контроль поверх аудита и внутренней верификации;
- привязка scope к инвариантам делает программу спецификационной, а не
  «попробуй сломать»;
- coordinated disclosure + публикация отчётов — доверие экосистемы.

Негативные / риски:
- бюджет выплат (mitigation: выделенный security budget из treasury,
  severity-таблица фикс. диапазоны);
- триаж-нагрузка на команду (mitigation: SLA по severity, дубликат-фильтры);
- bounty-спам low-качественных отчётов (mitigation: чёткое исключение из
  scope, reputation на платформе).

Нейтральные: расширение scope (новые подсистемы Stage 7/8) — amendment
этого ADR; выплаты — не consensus-объект, governance-процесс не требуется.
