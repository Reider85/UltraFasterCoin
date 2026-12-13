--------------------------- MODULE dag_consensus ---------------------------
\*dag_consensus.tla — скелет спецификации DAG-консенсуса UFC (Stage 0).
\*Источник: analytics/ARCHITECT.md §3.17 (security: threat model и verification),
\*          analytics/ARCHITECT.md §3.4 (BFT-ordering, Bullshark),
\*          docs/ADR/0002-bft-ordering-bullshark-vs-jolteon-hotstuff.md.
\*Дата: 2026-12-13.
\*Статус: СКЕЛЕТ. Это не верифицированная модель: CommitRule и Conflict(_, _)
\*        намеренно оставлены неопределёнными — детали фиксируются в ADR-0002
\*        и реализуются на Stage 3 (UFC-053), TLC-прогон — UFC-060.
\*        Нереализованная семантика не подменяется выдуманной (инвариант #29).

EXTENDS Naturals, FiniteSets

\* N — число валидаторов комитета, F — верхняя граница византийских.
\* Кворум 2f+1 и условие 3f+1<N заданы в ARCHITECT §3.3–§3.4 / ADR-0002.
CONSTANTS N, F
ASSUME N \in Nat /\ F \in Nat /\ N > 3 * F

\* Абстрактный оператор конфликта двух certified-блоков. Инстанцируется в Stage 3:
\* TODO(ADR-0002, Stage 3): определить Conflict через раунд, DAG-ссылки
\* и кворум 2f+1 (два разных блока одного раунда не могут быть оба финализированы).
CONSTANT Conflict(_, _)

VARIABLES rounds, certificates, finalized
vars == <<rounds, certificates, finalized>>

\* Начальное состояние — минимальный плейсхолдер, НЕ модель консенсуса.
\* TODO(Stage 3): заменить на реальную инициализацию DAG (UFC-053).
Init == rounds = {} /\ certificates = {} /\ finalized = {}

\* Переход не смоделирован: скелет задаёт только сигнатуру переменных.
\* TODO(ADR-0002, Stage 3): fast path (лидер над 2f+1 сертификатами r)
\* и slow path (асинхронные периоды), детерминированный порядок
\* (round, commit_rule, dag_block_id) — инвариант #5.
Next == UNCHANGED vars

Spec == Init /\ [][Next]_vars

\* Safety: не существуют два конфликтующих certified-блока, оба финализированы.
\* Relation Conflict(_, _) остаётся параметром модели до Stage 3.
NoConflictingFinal == \A b1, b2 \in finalized: ~Conflict(b1, b2)

\* Liveness: при partial synchrony коммит прогрессирует — множество
\* финализированных блоков когда-либо непусто.
\* TODO(Stage 3): добавить fairness-условия fast/slow path и модель partial
\* synchrony; текущая формулировка фиксирует намерение свойства, не доказательство.
Progress == <>(finalized # {})

THEOREM Spec => NoConflictingFinal
\* TODO(UFC-060): проверить NoConflictingFinal и Progress TLC на малых моделях
\* (N = 4, F = 1), после задания CommitRule в Stage 3.

=============================================================================
