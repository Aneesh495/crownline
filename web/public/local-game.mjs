const key = 'crownline-game';

export function persistLocalGame(storage, session, state, previous) {
  if (session?.role !== 'Local' || !state?.pdn || state.clock || state.outcome) return;
  try {
    if (!state.turns.length) {
      const saved = JSON.parse(storage.getItem(key) ?? 'null');
      if (previous?.turns.length && saved && saved.pdn === previous.pdn
          && saved.mode === session.mode && saved.policy === previous.policy) storage.removeItem(key);
      return;
    }
    storage.setItem(key, JSON.stringify({ pdn: state.pdn, mode: session.mode, policy: state.policy }));
  } catch { /* Storage may be unavailable. */ }
}
