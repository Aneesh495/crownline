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
