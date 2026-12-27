# Finite repetition-aware graph game study

A mathematical comparison on tiny synthetic directed game graphs, separate from Crownline's production draughts engine. A player moves a token along a listed transition and alternates turns. A position identity is (vertex, side to move). With no move, the current player loses; otherwise the specified second or third occurrence of a position is a draw.

The exact native solver expands a memoized state of the vertex, turn and complete bounded repetition counts. Each nonterminal expansion increases one count, so the state graph is finite. An expansion cap yields explicit unknown, not a draw or loss. This initial milestone independently compares a literal uncompressed path tree across every directed three-vertex graph and root (1536 cases) for threshold two.

A key counterexample uses graph [7,1,0] (0 points to all labels, 1 points to 0, 2 is terminal). The fresh history [1] loses while [0,0,1] draws, with the same final vertex and side. Thus vertex+side alone is not a valid recurrence key.

Run `cargo test --test abstract_repetition_study`. Next study milestones: exact optimal-action DAG with independent replay, state equivalence and bounded certificates, deterministic CLI/package.
