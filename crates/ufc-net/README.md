# ufc-net

P2P-слой UltraFasterCoin: собственный стек поверх TCP + Noise XX,
length-prefixed framing с проверкой размеров до аллокации, peer scoring и
rate limiting. Зависит только от `ufc-core`. Роль описана в
`analytics/ARCHITECT.md` §3.11 и ADR-0009.
