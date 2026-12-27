//! Standalone abstract finite graph games with repetition adjudication.
//! Vertices are fictional game labels, not production positions or locations.

use std::collections::BTreeMap;

const MAX_VERTICES: usize = 6;
const MAX_CELLS: usize = MAX_VERTICES * 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum StudyOutcome {
    Loss,
    Draw,
    Win,
}

impl StudyOutcome {
    fn opposite(self) -> Self {
        match self {
            Self::Loss => Self::Win,
            Self::Draw => Self::Draw,
            Self::Win => Self::Loss,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StudyError {
    Graph,
    History,
    Threshold,
    Budget,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StudyEvaluation {
    pub outcome: Option<StudyOutcome>,
    pub expanded_states: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct State {
    vertex: usize,
    turn: usize,
    visits: [u8; MAX_CELLS],
}

struct Solver<'a> {
    graph: &'a [u8],
    threshold: u8,
    budget: usize,
    expanded: usize,
    memo: BTreeMap<State, StudyOutcome>,
}

impl Solver<'_> {
    fn ended(&self, state: State) -> Option<StudyOutcome> {
        if self.graph[state.vertex] == 0 {
            Some(StudyOutcome::Loss)
        } else if state.visits[2 * state.vertex + state.turn] >= self.threshold {
            Some(StudyOutcome::Draw)
        } else {
            None
        }
    }

    fn visit(&mut self, state: State) -> Option<StudyOutcome> {
        if let Some(outcome) = self.ended(state) {
            return Some(outcome);
        }
        if let Some(&outcome) = self.memo.get(&state) {
            return Some(outcome);
        }
        if self.expanded >= self.budget {
            return None;
        }
        self.expanded += 1;
        let mut best = StudyOutcome::Loss;
        for vertex in 0..self.graph.len() {
            if self.graph[state.vertex] & (1u8 << vertex) == 0 {
                continue;
            }
            let mut next = state;
            next.vertex = vertex;
            next.turn ^= 1;
            next.visits[2 * vertex + next.turn] += 1;
            best = best.max(self.visit(next)?.opposite());
            if best == StudyOutcome::Win {
                break;
            }
        }
        self.memo.insert(state, best);
        Some(best)
    }
}

/// Evaluate a bounded abstract alternating game. Graph entries are bitsets
/// of outgoing vertices. History starts with side zero; repeated-state
/// identities include the side to move. No legal move is a loss before
/// repetition, and the threshold-th occurrence is a draw otherwise.
/// Returns an explicit unknown when the state expansion budget is exhausted.
/// This is not a production draughts rules or position-history implementation.
pub fn evaluate_study_history(
    graph: &[u8],
    history: &[usize],
    threshold: u8,
    budget: usize,
) -> Result<StudyEvaluation, StudyError> {
    if graph.is_empty()
        || graph.len() > MAX_VERTICES
        || graph.iter().any(|&row| row >> graph.len() != 0)
    {
        return Err(StudyError::Graph);
    }
    if !(2..=3).contains(&threshold) {
        return Err(StudyError::Threshold);
    }
    if budget > 500_000 {
        return Err(StudyError::Budget);
    }
    if history.is_empty() || history.iter().any(|&v| v >= graph.len()) {
        return Err(StudyError::History);
    }
    // Any legal history must terminate by one plus twice the vertex count
    // times threshold-1. Check before accumulating counts.
    if history.len() > 1 + 2 * graph.len() * usize::from(threshold - 1) {
        return Err(StudyError::History);
    }
    let mut solver = Solver {
        graph,
        threshold,
        budget,
        expanded: 0,
        memo: BTreeMap::new(),
    };
    let mut state = State {
        vertex: history[0],
        turn: 0,
        visits: [0; MAX_CELLS],
    };
    state.visits[2 * state.vertex] = 1;
    for &vertex in &history[1..] {
        if solver.ended(state).is_some() || graph[state.vertex] & (1u8 << vertex) == 0 {
            return Err(StudyError::History);
        }
        state.vertex = vertex;
        state.turn ^= 1;
        state.visits[2 * vertex + state.turn] += 1;
    }
    let outcome = solver.visit(state);
    Ok(StudyEvaluation {
        outcome,
        expanded_states: solver.expanded,
    })
}

/// A repetition-aware position in a finite synthetic game certificate.
/// Counts are indexed by twice the vertex plus the side to move.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct ProofPosition {
    pub vertex: usize,
    pub side: usize,
    pub counts: [u8; MAX_CELLS],
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProofNode {
    pub position: ProofPosition,
    pub outcome: StudyOutcome,
    /// Indices in the canonical position-sorted node array, in move order.
    pub children: Vec<usize>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StudyCertificate {
    pub root: usize,
    pub nodes: Vec<ProofNode>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProofError {
    Input(StudyError),
    Invalid,
}

fn proof_root(graph: &[u8], history: &[usize], threshold: u8) -> Result<ProofPosition, StudyError> {
    if graph.is_empty()
        || graph.len() > MAX_VERTICES
        || graph.iter().any(|&row| row >> graph.len() != 0)
    {
        return Err(StudyError::Graph);
    }
    if !(2..=3).contains(&threshold) {
        return Err(StudyError::Threshold);
    }
    if history.is_empty()
        || history.len() > 1 + 2 * graph.len() * usize::from(threshold - 1)
        || history.iter().any(|&v| v >= graph.len())
    {
        return Err(StudyError::History);
    }
    let mut counts = [0; MAX_CELLS];
    for (i, &vertex) in history.iter().enumerate() {
        let cell = 2 * vertex + i % 2;
        counts[cell] += 1;
        if let Some(&next) = history.get(i + 1) {
            if counts[cell] >= threshold || graph[vertex] & (1u8 << next) == 0 {
                return Err(StudyError::History);
            }
        }
    }
    Ok(ProofPosition {
        vertex: *history.last().unwrap(),
        side: (history.len() - 1) % 2,
        counts,
    })
}

type ProofTable = BTreeMap<ProofPosition, (StudyOutcome, Vec<ProofPosition>)>;

fn build_node(
    graph: &[u8],
    threshold: u8,
    position: ProofPosition,
    remaining: &mut usize,
    table: &mut ProofTable,
) -> Option<StudyOutcome> {
    if let Some(&(value, _)) = table.get(&position) {
        return Some(value);
    }
    *remaining = remaining.checked_sub(1)?;
    let mut children = Vec::new();
    let value = if graph[position.vertex] == 0 {
        StudyOutcome::Loss
    } else if position.counts[2 * position.vertex + position.side] >= threshold {
        StudyOutcome::Draw
    } else {
        let mut best = StudyOutcome::Loss;
        for vertex in 0..graph.len() {
            if graph[position.vertex] & (1u8 << vertex) == 0 {
                continue;
            }
            let mut next = position;
            next.vertex = vertex;
            next.side ^= 1;
            next.counts[2 * vertex + next.side] += 1;
            best = best.max(build_node(graph, threshold, next, remaining, table)?.opposite());
            children.push(next);
        }
        best
    };
    table.insert(position, (value, children));
    Some(value)
}

/// Build a complete finite outcome witness, not a principal variation.
/// Every legal successor is included, even after a winning choice is found.
/// The budget counts distinct nodes including terminals; exhaustion returns
/// None and never claims an outcome or emits a partial certificate.
pub fn build_study_certificate(
    graph: &[u8],
    history: &[usize],
    threshold: u8,
    budget: usize,
) -> Result<Option<StudyCertificate>, StudyError> {
    if budget > 500_000 {
        return Err(StudyError::Budget);
    }
    let root = proof_root(graph, history, threshold)?;
    let mut table = BTreeMap::new();
    let mut remaining = budget;
    if build_node(graph, threshold, root, &mut remaining, &mut table).is_none() {
        return Ok(None);
    }
    let index: BTreeMap<_, _> = table
        .keys()
        .enumerate()
        .map(|(i, &position)| (position, i))
        .collect();
    let nodes = table
        .into_iter()
        .map(|(position, (outcome, children))| ProofNode {
            position,
            outcome,
            children: children.iter().map(|p| index[p]).collect(),
        })
        .collect();
    Ok(Some(StudyCertificate {
        root: index[&root],
        nodes,
    }))
}

/// Independently replay all legal edges, check terminal precedence and
/// minimax values, then reject any unreachable or noncanonical node.
/// No search or trusted builder state is used. Each edge adds exactly one
/// count, so local value equations on the reachable DAG establish the root.
pub fn verify_study_certificate(
    graph: &[u8],
    history: &[usize],
    threshold: u8,
    certificate: &StudyCertificate,
) -> Result<StudyOutcome, ProofError> {
    let root = proof_root(graph, history, threshold).map_err(ProofError::Input)?;
    let nodes = &certificate.nodes;
    if nodes.len() > 500_000
        || nodes.get(certificate.root).map(|n| n.position) != Some(root)
        || nodes.windows(2).any(|w| w[0].position >= w[1].position)
    {
        return Err(ProofError::Invalid);
    }
    for node in nodes {
        let p = node.position;
        if p.vertex >= graph.len()
            || p.side > 1
            || p.counts.iter().any(|&v| v > threshold)
            || p.counts[2 * graph.len()..].iter().any(|&v| v != 0)
            || p.counts[2 * p.vertex + p.side] == 0
        {
            return Err(ProofError::Invalid);
        }
        let outgoing = graph[p.vertex];
        let expected = if outgoing == 0 {
            if !node.children.is_empty() {
                return Err(ProofError::Invalid);
            }
            StudyOutcome::Loss
        } else if p.counts[2 * p.vertex + p.side] == threshold {
            if !node.children.is_empty() {
                return Err(ProofError::Invalid);
            }
            StudyOutcome::Draw
        } else {
            if node.children.len() != outgoing.count_ones() as usize {
                return Err(ProofError::Invalid);
            }
            let mut child_ids = node.children.iter();
            let mut has_loss = false;
            let mut has_draw = false;
            for vertex in 0..graph.len() {
                if outgoing & (1u8 << vertex) == 0 {
                    continue;
                }
                let child = nodes
                    .get(*child_ids.next().ok_or(ProofError::Invalid)?)
                    .ok_or(ProofError::Invalid)?;
                let q = child.position;
                let cell = 2 * vertex + (1 - p.side);
                if q.vertex != vertex
                    || q.side != 1 - p.side
                    || (0..MAX_CELLS).any(|i| q.counts[i] != p.counts[i] + u8::from(i == cell))
                {
                    return Err(ProofError::Invalid);
                }
                has_loss |= child.outcome == StudyOutcome::Loss;
                has_draw |= child.outcome == StudyOutcome::Draw;
            }
            if has_loss {
                StudyOutcome::Win
            } else if has_draw {
                StudyOutcome::Draw
            } else {
                StudyOutcome::Loss
            }
        };
        if node.outcome != expected {
            return Err(ProofError::Invalid);
        }
    }
    let mut visited = vec![false; nodes.len()];
    let mut pending = vec![certificate.root];
    while let Some(i) = pending.pop() {
        if !visited[i] {
            visited[i] = true;
            pending.extend(nodes[i].children.iter().copied());
        }
    }
    if visited.iter().any(|&v| !v) {
        return Err(ProofError::Invalid);
    }
    Ok(nodes[certificate.root].outcome)
}

/// A compact witness uses the same node format but forgets counts for
/// lifted (vertex, side) identities that can never be visited again.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CompactStudyCertificate(pub StudyCertificate);

fn lifted_closure(graph: &[u8]) -> [u16; MAX_CELLS] {
    let mut rows = [0u16; MAX_CELLS];
    for (v, &outgoing) in graph.iter().enumerate() {
        for side in 0..2 {
            let cell = 2 * v + side;
            rows[cell] = 1 << cell;
            for w in 0..graph.len() {
                if outgoing & (1 << w) != 0 {
                    rows[cell] |= 1 << (2 * w + 1 - side);
                }
            }
        }
    }
    for k in 0..2 * graph.len() {
        let reachable = rows[k];
        for row in &mut rows[..2 * graph.len()] {
            if *row & (1 << k) != 0 {
                *row |= reachable;
            }
        }
    }
    rows
}

fn project_counts(mut p: ProofPosition, mask: u16) -> ProofPosition {
    for (i, count) in p.counts.iter_mut().enumerate() {
        if mask & (1 << i) == 0 {
            *count = 0;
        }
    }
    p
}

fn compact_node(
    graph: &[u8],
    threshold: u8,
    position: ProofPosition,
    reachable: &[u16; MAX_CELLS],
    budget: &mut usize,
    table: &mut ProofTable,
) -> Option<StudyOutcome> {
    if let Some(&(value, _)) = table.get(&position) {
        return Some(value);
    }
    *budget = budget.checked_sub(1)?;
    let mut children = Vec::new();
    let mut value = StudyOutcome::Loss;
    if graph[position.vertex] != 0 {
        if position.counts[2 * position.vertex + position.side] >= threshold {
            value = StudyOutcome::Draw;
        } else {
            for w in 0..graph.len() {
                if graph[position.vertex] & (1 << w) == 0 {
                    continue;
                }
                let mut next = position;
                next.vertex = w;
                next.side = 1 - next.side;
                let cell = 2 * w + next.side;
                next.counts[cell] += 1;
                next = project_counts(next, reachable[cell]);
                value = value.max(
                    compact_node(graph, threshold, next, reachable, budget, table)?.opposite(),
                );
                children.push(next);
            }
        }
    }
    table.insert(position, (value, children));
    Some(value)
}

/// Compute the exact reachable quotient without first building the full DAG.
/// Reachable identities never expand along an edge. When the reachable set
/// stays the same, exactly one retained count increases. These facts supply
/// a strict lexicographic rank despite the discarded historical counts.
pub fn build_compact_study_certificate(
    graph: &[u8],
    history: &[usize],
    threshold: u8,
    budget: usize,
) -> Result<Option<CompactStudyCertificate>, StudyError> {
    if budget > 500_000 {
        return Err(StudyError::Budget);
    }
    let initial = proof_root(graph, history, threshold)?;
    let reachable = lifted_closure(graph);
    let root = project_counts(initial, reachable[2 * initial.vertex + initial.side]);
    let mut remaining = budget;
    let mut table = BTreeMap::new();
    if compact_node(
        graph,
        threshold,
        root,
        &reachable,
        &mut remaining,
        &mut table,
    )
    .is_none()
    {
        return Ok(None);
    }
    let index: BTreeMap<_, _> = table
        .keys()
        .enumerate()
        .map(|(i, &position)| (position, i))
        .collect();
    let nodes = table
        .into_iter()
        .map(|(position, (outcome, children))| ProofNode {
            position,
            outcome,
            children: children.iter().map(|p| index[p]).collect(),
        })
        .collect();
    Ok(Some(CompactStudyCertificate(StudyCertificate {
        root: index[&root],
        nodes,
    })))
}

// Independent reachability via explicit graph traversal, not the builder's
// transitive-closure matrix or projection function.
fn replay_reachable(graph: &[u8], vertex: usize, side: usize) -> u16 {
    let mut seen = 0u16;
    let mut todo = vec![(vertex, side)];
    while let Some((v, s)) = todo.pop() {
        if seen & (1 << (2 * v + s)) != 0 {
            continue;
        }
        seen |= 1 << (2 * v + s);
        for w in 0..graph.len() {
            if graph[v] & (1 << w) != 0 {
                todo.push((w, 1 - s));
            }
        }
    }
    seen
}

/// Replay a compact witness independently and verify all transitions and
/// local values, reachable-state closure, and strictly increasing rank.
pub fn verify_compact_study_certificate(
    graph: &[u8],
    history: &[usize],
    threshold: u8,
    certificate: &CompactStudyCertificate,
) -> Result<StudyOutcome, ProofError> {
    let mut root = proof_root(graph, history, threshold).map_err(ProofError::Input)?;
    let mask = replay_reachable(graph, root.vertex, root.side);
    for (i, count) in root.counts.iter_mut().enumerate() {
        if mask & (1 << i) == 0 {
            *count = 0;
        }
    }
    let nodes = &certificate.0.nodes;
    let root_id = certificate.0.root;
    if nodes.len() > 500_000
        || nodes.get(root_id).map(|n| n.position) != Some(root)
        || nodes.windows(2).any(|w| w[0].position >= w[1].position)
    {
        return Err(ProofError::Invalid);
    }
    for node in nodes {
        let p = node.position;
        if p.vertex >= graph.len() || p.side > 1 {
            return Err(ProofError::Invalid);
        }
        let mask = replay_reachable(graph, p.vertex, p.side);
        if p.counts[2 * p.vertex + p.side] == 0
            || p.counts
                .iter()
                .enumerate()
                .any(|(i, &c)| c > threshold || (mask & (1 << i) == 0 && c != 0))
        {
            return Err(ProofError::Invalid);
        }
        let outgoing = graph[p.vertex];
        let expected = if outgoing == 0 || p.counts[2 * p.vertex + p.side] == threshold {
            if !node.children.is_empty() {
                return Err(ProofError::Invalid);
            }
            if outgoing == 0 {
                StudyOutcome::Loss
            } else {
                StudyOutcome::Draw
            }
        } else {
            if node.children.len() != outgoing.count_ones() as usize {
                return Err(ProofError::Invalid);
            }
            let mut children = node.children.iter();
            let mut has_loss = false;
            let mut has_draw = false;
            for w in 0..graph.len() {
                if outgoing & (1 << w) == 0 {
                    continue;
                }
                let child = nodes
                    .get(*children.next().ok_or(ProofError::Invalid)?)
                    .ok_or(ProofError::Invalid)?;
                let q = child.position;
                let side = 1 - p.side;
                if q.vertex != w || q.side != side {
                    return Err(ProofError::Invalid);
                }
                let next_mask = replay_reachable(graph, w, side);
                if next_mask & !mask != 0 {
                    return Err(ProofError::Invalid);
                }
                for i in 0..MAX_CELLS {
                    let expected = if next_mask & (1 << i) != 0 {
                        p.counts[i] + u8::from(i == 2 * w + side)
                    } else {
                        0
                    };
                    if q.counts[i] != expected {
                        return Err(ProofError::Invalid);
                    }
                }
                let sum = |x: ProofPosition| x.counts.iter().map(|&c| u16::from(c)).sum::<u16>();
                if (12 - next_mask.count_ones(), sum(q)) <= (12 - mask.count_ones(), sum(p)) {
                    return Err(ProofError::Invalid);
                }
                has_loss |= child.outcome == StudyOutcome::Loss;
                has_draw |= child.outcome == StudyOutcome::Draw;
            }
            if has_loss {
                StudyOutcome::Win
            } else if has_draw {
                StudyOutcome::Draw
            } else {
                StudyOutcome::Loss
            }
        };
        if node.outcome != expected {
            return Err(ProofError::Invalid);
        }
    }
    let mut visited = vec![false; nodes.len()];
    let mut pending = vec![root_id];
    while let Some(i) = pending.pop() {
        if !visited[i] {
            visited[i] = true;
            pending.extend(nodes[i].children.iter().copied());
        }
    }
    if visited.iter().any(|&v| !v) {
        return Err(ProofError::Invalid);
    }
    Ok(nodes[root_id].outcome)
}

/// A detached proof records the original finite graph and legal history,
/// together with either the full or reachability-quotiented outcome DAG.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DetachedProof {
    Full(StudyCertificate),
    Compact(CompactStudyCertificate),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StudyProofDocument {
    pub graph: Vec<u8>,
    pub history: Vec<usize>,
    pub threshold: u8,
    pub proof: DetachedProof,
}

/// Bounds the canonical detached format (500,000 nodes with at most six
/// children apiece fit within this explicitly bounded representation).
pub const MAX_DOCUMENT_BYTES: usize = 64 * 1024 * 1024;

fn proof_csv<T: ToString>(items: &[T]) -> String {
    items
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join(",")
}

fn parse_proof_csv<T: std::str::FromStr>(text: &str, limit: usize) -> Result<Vec<T>, ProofError> {
    if text.is_empty() {
        return Ok(Vec::new());
    }
    let mut values = Vec::new();
    for token in text.split(',') {
        if values.len() == limit {
            return Err(ProofError::Invalid);
        }
        values.push(token.parse().map_err(|_| ProofError::Invalid)?);
    }
    Ok(values)
}

fn named_value(value: StudyOutcome) -> &'static str {
    match value {
        StudyOutcome::Loss => "loss",
        StudyOutcome::Draw => "draw",
        StudyOutcome::Win => "win",
    }
}

impl StudyProofDocument {
    /// Build a complete witness under the declared node budget. Exhaustion
    /// returns None rather than a misleading partial proof.
    pub fn build(
        graph: &[u8],
        history: &[usize],
        threshold: u8,
        budget: usize,
        compact: bool,
    ) -> Result<Option<Self>, StudyError> {
        let proof = if compact {
            build_compact_study_certificate(graph, history, threshold, budget)?
                .map(DetachedProof::Compact)
        } else {
            build_study_certificate(graph, history, threshold, budget)?.map(DetachedProof::Full)
        };
        Ok(proof.map(|proof| Self {
            graph: graph.to_vec(),
            history: history.to_vec(),
            threshold,
            proof,
        }))
    }

    pub fn node_count(&self) -> usize {
        match &self.proof {
            DetachedProof::Full(cert) => cert.nodes.len(),
            DetachedProof::Compact(cert) => cert.0.nodes.len(),
        }
    }

    /// Every accepted value is re-derived from the original finite graph,
    /// not trusted from the document's claimed minimax values.
    pub fn verify(&self) -> Result<StudyOutcome, ProofError> {
        match &self.proof {
            DetachedProof::Full(cert) => {
                verify_study_certificate(&self.graph, &self.history, self.threshold, cert)
            }
            DetachedProof::Compact(cert) => {
                verify_compact_study_certificate(&self.graph, &self.history, self.threshold, cert)
            }
        }
    }

    /// Stable, decimal-only canonical representation with one row per node.
    pub fn encode(&self) -> String {
        use std::fmt::Write;
        let (mode, cert) = match &self.proof {
            DetachedProof::Full(cert) => ("full", cert),
            DetachedProof::Compact(cert) => ("compact", &cert.0),
        };
        let mut out = format!(
            "crownline-proof-v1\ngraph={}\nhistory={}\nthreshold={}\nmode={}\nroot={}\nnodes={}\n",
            proof_csv(&self.graph),
            proof_csv(&self.history),
            self.threshold,
            mode,
            cert.root,
            cert.nodes.len()
        );
        for node in &cert.nodes {
            writeln!(
                out,
                "node={}:{}:{}:{}:{}",
                node.position.vertex,
                node.position.side,
                proof_csv(&node.position.counts),
                named_value(node.outcome),
                proof_csv(&node.children)
            )
            .unwrap();
        }
        out
    }

    /// Read only bounded canonical data; this is parsing, not verification.
    /// A decoded proof must still pass verify() before reporting an outcome.
    pub fn decode(input: &str) -> Result<Self, ProofError> {
        if input.len() > MAX_DOCUMENT_BYTES {
            return Err(ProofError::Invalid);
        }
        let mut lines = input.lines();
        if lines.next() != Some("crownline-proof-v1") {
            return Err(ProofError::Invalid);
        }
        fn field<'a>(lines: &mut std::str::Lines<'a>, prefix: &str) -> Result<&'a str, ProofError> {
            lines
                .next()
                .and_then(|line| line.strip_prefix(prefix))
                .ok_or(ProofError::Invalid)
        }
        let graph = parse_proof_csv::<u8>(field(&mut lines, "graph=")?, MAX_VERTICES)?;
        let history = parse_proof_csv::<usize>(field(&mut lines, "history=")?, 25)?;
        let threshold = field(&mut lines, "threshold=")?
            .parse::<u8>()
            .map_err(|_| ProofError::Invalid)?;
        let compact = match field(&mut lines, "mode=")? {
            "full" => false,
            "compact" => true,
            _ => return Err(ProofError::Invalid),
        };
        let root = field(&mut lines, "root=")?
            .parse::<usize>()
            .map_err(|_| ProofError::Invalid)?;
        let count = field(&mut lines, "nodes=")?
            .parse::<usize>()
            .map_err(|_| ProofError::Invalid)?;
        if count == 0 || count > 500_000 || root >= count {
            return Err(ProofError::Invalid);
        }
        let mut nodes = Vec::with_capacity(count.min(input.len() / 10));
        for _ in 0..count {
            let row = field(&mut lines, "node=")?;
            let mut fields = row.split(':');
            let vertex = fields
                .next()
                .and_then(|s| s.parse::<usize>().ok())
                .ok_or(ProofError::Invalid)?;
            let side = fields
                .next()
                .and_then(|s| s.parse::<usize>().ok())
                .ok_or(ProofError::Invalid)?;
            let counts: [u8; MAX_CELLS] =
                parse_proof_csv(fields.next().ok_or(ProofError::Invalid)?, MAX_CELLS)?
                    .try_into()
                    .map_err(|_| ProofError::Invalid)?;
            let outcome = match fields.next() {
                Some("loss") => StudyOutcome::Loss,
                Some("draw") => StudyOutcome::Draw,
                Some("win") => StudyOutcome::Win,
                _ => return Err(ProofError::Invalid),
            };
            let children =
                parse_proof_csv(fields.next().ok_or(ProofError::Invalid)?, MAX_VERTICES)?;
            if fields.next().is_some() {
                return Err(ProofError::Invalid);
            }
            nodes.push(ProofNode {
                position: ProofPosition {
                    vertex,
                    side,
                    counts,
                },
                outcome,
                children,
            });
        }
        if lines.next().is_some() {
            return Err(ProofError::Invalid);
        }
        let cert = StudyCertificate { root, nodes };
        let document = Self {
            graph,
            history,
            threshold,
            proof: if compact {
                DetachedProof::Compact(CompactStudyCertificate(cert))
            } else {
                DetachedProof::Full(cert)
            },
        };
        if document.encode() != input {
            return Err(ProofError::Invalid);
        }
        Ok(document)
    }
}

/// A history orbit witness under genuine graph automorphisms, after
/// forgetting only parity-unreachable repetition coordinates.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HistoryOrbitCertificate {
    pub graph: Vec<u8>,
    pub history: Vec<usize>,
    pub threshold: u8,
    pub permutation: Vec<usize>,
    pub canonical: ProofPosition,
    pub automorphisms: usize,
    pub orbit_size: usize,
    pub representative: StudyProofDocument,
}

// Enumerate only bijections retaining every directed adjacency bit.
fn graph_automorphisms(graph: &[u8]) -> Vec<Vec<usize>> {
    fn enumerate(
        graph: &[u8],
        partial: &mut Vec<usize>,
        used: u8,
        result: &mut Vec<Vec<usize>>,
    ) {
        if partial.len() == graph.len() {
            result.push(partial.clone());
            return;
        }
        let from = partial.len();
        for to in 0..graph.len() {
            if used & (1 << to) != 0 || (graph[from] >> from & 1) != (graph[to] >> to & 1) {
                continue;
            }
            if partial.iter().enumerate().any(|(i, &j)| {
                (graph[from] >> i & 1) != (graph[to] >> j & 1)
                    || (graph[i] >> from & 1) != (graph[j] >> to & 1)
            }) {
                continue;
            }
            partial.push(to);
            enumerate(graph, partial, used | (1 << to), result);
            partial.pop();
        }
    }
    let mut result = Vec::new();
    enumerate(graph, &mut Vec::new(), 0, &mut result);
    result
}

fn relabel_position(position: ProofPosition, permutation: &[usize]) -> ProofPosition {
    let mut counts = [0; MAX_CELLS];
    for (i, &j) in permutation.iter().enumerate() {
        counts[2 * j] = position.counts[2 * i];
        counts[2 * j + 1] = position.counts[2 * i + 1];
    }
    ProofPosition {
        vertex: permutation[position.vertex],
        side: position.side,
        counts,
    }
}

// Different enumeration order and edge predicate for detached replay:
// lexicographic complete permutations, no builder prefix pruning.
fn next_permutation(p: &mut [usize]) -> bool {
    let Some(i) = (0..p.len().saturating_sub(1))
        .rev()
        .find(|&i| p[i] < p[i + 1])
    else {
        return false;
    };
    let j = (i + 1..p.len()).rev().find(|&j| p[j] > p[i]).unwrap();
    p.swap(i, j);
    p[i + 1..].reverse();
    true
}

impl HistoryOrbitCertificate {
    /// Canonicalize a history to the least projected position in its orbit
    /// and produce a complete compact proof for that representative path.
    pub fn build(
        graph: &[u8],
        history: &[usize],
        threshold: u8,
        budget: usize,
    ) -> Result<Option<Self>, StudyError> {
        let root = proof_root(graph, history, threshold)?;
        let root = project_counts(root, lifted_closure(graph)[2 * root.vertex + root.side]);
        let group = graph_automorphisms(graph);
        let mut images = std::collections::BTreeSet::new();
        let mut best: Option<(ProofPosition, Vec<usize>)> = None;
        for p in &group {
            let image = relabel_position(root, p);
            images.insert(image);
            let candidate = (image, p.clone());
            if best.as_ref().is_none_or(|b| candidate < *b) {
                best = Some(candidate);
            }
        }
        // Identity is always a graph automorphism.
        let (canonical, permutation) = best.unwrap();
        let mapped: Vec<_> = history.iter().map(|&v| permutation[v]).collect();
        let proof = StudyProofDocument::build(graph, &mapped, threshold, budget, true)?;
        Ok(proof.map(|representative| Self {
            graph: graph.to_vec(),
            history: history.to_vec(),
            threshold,
            permutation,
            canonical,
            automorphisms: group.len(),
            orbit_size: images.len(),
            representative,
        }))
    }

    /// Independently enumerate every possible relabeling, count its actual
    /// orbit images, compare the chosen minimal state and mapped history,
    /// then replay the complete representative proof.
    pub fn verify(&self) -> Result<StudyOutcome, ProofError> {
        let graph = &self.graph;
        let mut initial =
            proof_root(graph, &self.history, self.threshold).map_err(ProofError::Input)?;
        let reachable = replay_reachable(graph, initial.vertex, initial.side);
        for (i, c) in initial.counts.iter_mut().enumerate() {
            if reachable & (1 << i) == 0 {
                *c = 0;
            }
        }
        let mut images = std::collections::BTreeSet::new();
        let mut group_count = 0;
        let mut best: Option<(ProofPosition, Vec<usize>)> = None;
        let mut p: Vec<_> = (0..graph.len()).collect();
        loop {
            if (0..graph.len()).all(|a| {
                (0..graph.len()).all(|b| (graph[a] >> b & 1) == (graph[p[a]] >> p[b] & 1))
            }) {
                group_count += 1;
                // Invert the mapping to compute image coordinates, in
                // contrast to the producer's direct assignment of counts.
                let mut counts = [0; MAX_CELLS];
                for j in 0..graph.len() {
                    let i = p.iter().position(|&v| v == j).unwrap();
                    counts[2 * j..2 * j + 2].copy_from_slice(&initial.counts[2 * i..2 * i + 2]);
                }
                let q = ProofPosition {
                    vertex: p[initial.vertex],
                    side: initial.side,
                    counts,
                };
                images.insert(q);
                let candidate = (q, p.clone());
                if best.as_ref().is_none_or(|b| candidate < *b) {
                    best = Some(candidate);
                }
            }
            if !next_permutation(&mut p) {
                break;
            }
        }
        if best != Some((self.canonical, self.permutation.clone()))
            || self.automorphisms != group_count
            || self.orbit_size != images.len()
        {
            return Err(ProofError::Invalid);
        }
        let mapped: Vec<_> = self.history.iter().map(|&v| self.permutation[v]).collect();
        if self.representative.graph != *graph
            || self.representative.history != mapped
            || self.representative.threshold != self.threshold
        {
            return Err(ProofError::Invalid);
        }
        let DetachedProof::Compact(cert) = &self.representative.proof else {
            return Err(ProofError::Invalid);
        };
        if cert.0.nodes.get(cert.0.root).map(|n| n.position) != Some(self.canonical) {
            return Err(ProofError::Invalid);
        }
        self.representative.verify()
    }
}
