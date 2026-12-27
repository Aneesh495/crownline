# Finite repetition-aware graph game study

A mathematical comparison on tiny synthetic directed game graphs, separate from Crownline's production draughts engine. A player moves a token along a listed transition and alternates turns. A position identity is (vertex, side to move). With no move, the current player loses; otherwise the specified second or third occurrence of a position is a draw.

The exact native solver expands a memoized state of the vertex, turn and complete bounded repetition counts. Each nonterminal expansion increases one count, so the state graph is finite. An expansion cap yields explicit unknown, not a draw or loss. This initial milestone independently compares a literal uncompressed path tree across every directed three-vertex graph and root (1536 cases) for threshold two.

A key counterexample uses graph [7,1,0] (0 points to all labels, 1 points to 0, 2 is terminal). The fresh history [1] loses while [0,0,1] draws, with the same final vertex and side. Thus vertex+side alone is not a valid recurrence key.

Run `cargo test --test abstract_repetition_study`. Next study milestones: exact optimal-action DAG with independent replay, state equivalence and bounded certificates, deterministic CLI/package.

## Complete outcome certificates

The native certificate builder enumerates the complete reachable DAG, including
every legal choice even when a winning action exists. Nodes are canonically
ordered by vertex, side and repetition counts, and each lists successor indices
in ascending move-label order. The verifier replays every edge using the
original graph, checks no-move loss before repetition draw, recomputes each
local minimax equation, and rejects unreachable or duplicate positions.
Since each edge strictly increases the sum of visit counts, these equations
have a unique backward-induction solution. A budget counts all distinct nodes
including terminals; insufficient budget produces no certificate. This is not
a proof about a production draughts engine.

The literal path-tree controls compare all 1,536 roots, plus threshold-three
and noninitial history cases, and include exact budget tests. Negative controls
modify a value, omit or reorder moves, substitute a nonexistent edge, alter
visit counts, reorder positions and add duplicate or unreachable positions.

## Exact history quotient

Only lifted identities reachable from the current (vertex, side) can ever
be visited again. The compact solver zeros all other counts and builds the
quotient directly, using Boolean transitive closure. An independent verifier
uses graph traversal instead. Each transition either reduces the reachable set
or retains it and increases the sum of retained counts; lexicographic rank
therefore increases even when a coordinate disappears.

Across all 512 three-label graphs, pooling the three fresh roots separately
for each graph, the independent model counts 14,934 full versus 13,074
projected states, a reduction in 264 graphs. The complete graph need not
benefit. Two distinct legal histories of [7,6,4] have identical compact
terminal witnesses; discarding a reachable count would not in general be
valid. The native suite compares all root outcomes with literal path trees,
replays compact certificates, and checks exact exhaustion and tampering.


## Detached proof and offline source package

The canonical document binds the exact fictional graph, history, threshold,
mode, root and complete proof DAG. The independent full and compact verifiers
replay all corresponding transitions and minimax equations from that input.
Parsing alone never certifies an outcome. The format has bounded size, rejects
noncanonical encodings and accepts no partial proof on budget exhaustion.

To build a reproducible isolated source archive:

```sh
python3 tools/package_repetition_study.py /tmp/crownline-study.tar.gz
```

Extract in an empty directory and compile directly without Cargo dependencies:

```sh
rustc --edition=2024 -O study/crownline_repetition.rs -o crownline-study
./crownline-study build compact 7,1,0 0,0,1 2 1000 > proof.txt
./crownline-study verify < proof.txt
```

The graph uses decimal outgoing adjacency bitsets. This example verifies a
draw. A budget too small for the complete witness reports unknown and emits no
certificate. Native acceptance compares 3,072 full/compact documents against
the previously independent path-tree-tested solver, rejects altered history,
values and node coverage, and compiles two byte-identical source archives
in a separate temporary directory. No actual draughts session is read.


## Graph automorphism history orbits

A graph automorphism must preserve every directed adjacency, including
self-loops. Relabeling a history by such a permutation preserves the game.
The orbit certificate first forgets only parity-unreachable history counts,
then selects the least position among all graph automorphisms, with the
least permutation as deterministic tie break. It includes a complete compact
outcome document for the representative history.

The independent replay enumerates complete permutations separately, checks
every adjacency, reconstructs all image states and verifies the representative
path and outcome. A non-bijective or false automorphism, changed orbit size,
changed state or substituted representative is rejected. For all 512
three-vertex directed graphs, 1,536 fresh roots collapse to 1,436 orbit
classes, with reductions in 92 graphs (420 have identity-only automorphisms).
For the complete three-vertex graph the history [0,1,2] has six distinct
images and the canonical representative history [2,1,0] remains a draw.
These are finite mathematical equivalences, not a production board engine.

Use `./crownline-study orbit 7,7,7 0,1,2 2 1000` to compute and independently
verify the orbit summary and representative outcome in the isolated CLI.
