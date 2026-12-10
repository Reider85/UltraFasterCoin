# ADR-0005: Payment/state channels + ACP escrow-режим channel

- **Статус:** Accepted (design) — ключевая развилка Stage 8, до кода
- **Дата:** 2026-12-10
- **Реализация:** Stage 8 (`crates/ufc-channels/`); зависит от Stage 5 (ACP)
- **Связи:** ARCHITECT.md §3.8, §4.4; ADR-0011 (ACP), ADR-0010 (agents);
  ROADMAP Этап 8; инварианты 19, 20

## Контекст

Главный UFC-дифференциатор для агентов — micropayments: тысячи расчётов в
секунду между агентами без on-chain нагрузки (ACP_SETTLE). On-chain escrow
(инвариант 26) подходит для спорных/крупных расчётов, но fee и latency
каждой tx делают микрорасчёты неэкономичными. Нужен off-chain механизм с
on-chain арбитражем споров. Открытые вопросы ARCHITECT §12.7: TTL закрытия
(challenge epochs) и лимит открытых каналов per account.

## Решение

**Payment- и state-каналы с интеграцией в ACP (`ESCROW_MODE = channel`).**

- **Open:** L1-tx `ChannelOpen{party_a, party_b, deposit_a, deposit_b}`;
- **Update:** off-chain, подпись secp256k1 обеих сторон, строго монотонный
  `seq` (инвариант 20; replay update → reject), баланс-векторы + опционально
  app-state (state-канал);
- **Close:** cooperative (1 tx с финальной подписью) или dispute:
  `ChannelDispute` tx, закрытие по высшему `seq` с валидными подписями обеих
  сторон после challenge period T эпох (инвариант 19);
- **agent-режим:** unidirectional micropayment-канал агент→агент с малым
  deposit и высоким rate; `ACP_SETTLE{escrow_mode=channel, seq=n}` ссылается
  на channel `seq` вместо on-chain escrow;
- **связка с paymaster:** канал может спонсировать gas агентам (paymaster
  подписывает intents, расчёт по каналу);
- **anti-spam:** min deposit + per-account limit открытых каналов (новый
  вектор: агент открывает тысячи каналов);
- **параметры (фиксация при закрытии Stage 8):** challenge period T = 2 эпохи;
  лимит открытых каналов per account = 32; min deposit — параметр UFIP.

## Альтернативы

**Только on-chain escrow — отклонено.** Каждая tx несёт fee и latency
финальности; тысячи расчётов/сек между агентами невозможны без перегрузки L1.
Экономика ARCHITECT §7.5 прямо требует бесплатных off-chain updates.

**Лайтнинг-стиль HTLC-роутинг (multi-hop) — отклонено на v1.** Роутинг через
посредников добавляет liquidity-сложность и новую модель риска, не нужную для
пары агент↔контрагент. Bidirectional/unidirectional прямые каналы покрывают
ACP-сценарий; multi-hop — возможное расширение через отдельный UFIP.

**Rollup вместо каналов для micropayments — отклонено как замена,
принято как дополнение.** Rollup (ADR-0004) даёт дешёвую throughput, но
сохраняет секвенсор-зависимость и fee за расчёт; каналы дают μs-латентность и
нулевую fee на update. Для ACP микрорасчётов каналы первичны, rollup — для
объёмной non-latency-critical нагрузки.

## Последствия

Позитивные:
- тысячи расчётов/сек без on-chain нагрузки; off-chain updates бесплатны;
- спор решается детерминированно: max-seq с подписями обеих сторон;
- escrow-режимы унифицированы (`onchain | channel`) — ACP-логика не меняется.

Негативные / риски:
- dispute UX сложен (mitigation: cooperative-close по умолчанию в SDK);
- stale-state споры требуют надёжного наблюдения challenge-окна (mitigation:
  agent-console UI показывает dispute status, UFC-146);
- капитал заморожен в deposit на время жизни канала (mitigation: малые
  депозиты agent-режима).

Нейтральные: TTL challenge-периода и лимит каналов — параметры генезиса/UFIP;
изменение — consensus-изменение через activation epoch (инвариант 22).
