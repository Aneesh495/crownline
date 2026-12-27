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
