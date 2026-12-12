# ufc-node

Сборка узла UltraFasterCoin: runtime, EventBus, загрузка конфигурации и
последовательный запуск подсистем (net, DAG, ordering, executor, api/mcp/acp).
Собирает `ufc-core`, `ufc-net`, `ufc-storage`, `ufc-wallet` и предоставляет
публичные интерфейсы для `ufc-api`. См. `analytics/ARCHITECT.md` §3, §9.1, §4.6.
