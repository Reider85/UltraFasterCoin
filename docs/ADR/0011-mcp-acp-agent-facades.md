# ADR-0011: Agent-фасады — MCP-сервер + ACP-протокол без центра

- **Статус:** Accepted (design) — Stage 5, до кода
- **Дата:** 2026-12-10
- **Реализация:** Stage 5 (`crates/ufc-mcp/`, ACP в `ufc-net` + `ufc-api`)
- **Связи:** ARCHITECT.md §3.13, §14; наследование Strangecoin ADR-0029 (MCP),
  ADR-0030 (ACP); ADR-0010; инварианты 23, 25, 26; ROADMAP Этап 5

## Контекст

Агенты (LLM-рантаймы) нуждаются в детерминированном доступе к состоянию цепи
и в координации задач/расчётов с другими агентами. Требования: машинный
интерфейс к chain state, анти tool-poisoning, децентрализованная координация
без реестра, replay-защита. Кандидаты: MCP (стандарт LLM-тулбокса),
sобственный plugin-протокол, централизованная оркестрация.

## Решение

**MCP + ACP, как в Strangecoin, переносится в UFC.**

**MCP (crate `ufc-mcp`):**
- tools: `get_block/get_round/get_balance/get_nonce/submit_tx/call_contract/
  estimate_fee/subscribe_events/get_channel`;
- resources: `chain://tip`, `chain://round/{r}`, `chain://tx/{txid}`,
  `chain://shard/{s}`, `chain://channel/{id}`;
- transports: stdio + HTTP+SSE (Noise-auth); pagination + session auth;
- **детерминизм output** (pure function от chain state) + **подпись ответов
  node-identity** — анти V-MCP-01/tool-poisoning (инвариант 23).

**ACP (crate `ufc-net` + `ufc-api`):**
- wire: `ACP_NEGOTIATE/TASK/SETTLE/REVOKE` поверх Noise; relay через
  `agent_acpSend` для агентов без P2P;
- lifecycle state machine persisted: `NEGOTIATED → TASKED → SETTLED | REVOKED
  | TIMEOUT` (инвариант 26); double settle → typed reject;
- escrow-режимы: `onchain` (txid) с Stage 5; `channel` (seq) — Stage 8
  (ADR-0005);
- replay protection per (agent, counterparty), agent_nonce монотонный
  (инвариант 25); rate limit, nonce-window, ban (threat 26);
- key isolation: handlers не имеют доступа к `OperatorKeystore` (инвариант 24).

## Альтернативы

**Собственный LLM-plugin протокол — отклонено (anti-goal ARCHITECT §11).**
MCP — уже стандарт де-факто для LLM-тулбоксов; собственный протокол вынудил
бы каждого производителя агентов писать коннектор. Наследование ADR-0029
Strangecoin включает практику пинования версий спеки против churn.

**Централизованная платформа координации агентов (оркестратор-сервис) —
отклонено.** Противоречит принципу децентрализации и создаёт доверенную
сторону, обязательную для расчётов; ACP-сессии ведутся между сторонами с
on-chain арбитражем (escrow/каналы).

**Только JSON-RPC (без MCP/ACP) — отклонено.** RPC не даёт semantic-границы
для LLM (tools/resources) и не решает anti-poisoning; агент-рантаймам пришлось
бы строить свои обёртки — fragmentation.

## Последствия

Позитивные:
- мгновенная интеграция с любым MCP-совместимым рантаймом;
- детерминизм + подпись ответов делает MCP-слой верифицируемым;
- ACP lifecycle persisted → восстановление сессий после рестарта узла.

Негативные / риски:
- MCP/ACP spec churn (mitigation: пиновать версии — наследование ADR-0029
  amendment 14);
- relay через RPC — доверие к узлу-ретранслятору для не-P2P агентов
  (mitigation: подписи сообщений и escrow-верификация инвариантом 25);
- расширение протоколов (новые tools/wire-сообщения) — только через
  non-consensus amendment с golden-векторами.

Нейтральные: MCP-ресурсы `chain://shard/{s}` и `chain://channel/{id}` до
Stage 7/8 — typed stubs (honesty, инвариант 29).
