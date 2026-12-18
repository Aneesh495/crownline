import { test } from 'node:test';
import assert from 'node:assert/strict';
import { randomUUID } from 'node:crypto';
import { withServer } from './support.mjs';
import { persistLocalGame } from '../public/local-game.mjs';

test('competitive room authenticates both seats and isolates private operations', async t => {
  const { api } = await withServer(t);
  const { status, json: black } = await api('/api/session', { mode: 'room', clock: { initial_ms: 180_000, increment_ms: 2_000 } });
  assert.equal(status, 201);
  const path = '/api/session/' + black.id;
  assert.equal(black.waiting, true);
  assert.equal((await api(path + '/state')).status, 401);
  assert.equal((await api(path + '/join', { invite: 'x'.repeat(43) })).status, 403);
  const { json: white } = await api(path + '/join', { invite: black.invite });
  assert.equal(white.role, 'White');
  assert.equal((await api(path + '/join', { invite: black.invite })).status, 403);
  const move = { actor: 'White', revision: 0, command_id: randomUUID(), command: { kind: 'move', turn: '9-13' } };
  assert.equal((await api(path + '/act', move, white.token)).status, 422);
  const [played, duplicate] = await Promise.all([api(path + '/act', move, black.token), api(path + '/act', move, black.token)]);
  assert.equal(played.status, 200);
  assert.deepEqual(played, duplicate);
  assert.equal(played.json.state.pdn, null);
  assert.equal(played.json.state.revision, 1);
  assert.equal((await api(path + '/act', { ...move, actor: 'Black' }, black.token)).status, 409);
  assert.equal((await api(path + '/act', { ...move, command_id: randomUUID() }, black.token)).status, 409);
  assert.equal((await api(path + '/study', { op: 'analyze' }, white.token)).status, 403);
  assert.equal((await api(path + '/act', { ...move, command: { kind: 'takeback' } }, white.token)).status, 403);
  const rejoined = await api(path + '/state', undefined, white.token);
  assert.equal(rejoined.json.state.fen, played.json.state.fen);
  const resign = { revision: 1, command_id: randomUUID(), command: { kind: 'resign' } };
  assert.equal((await api(path + '/act', resign, white.token)).json.state.outcome.winner, 'Black');
  assert.equal((await api(path + '/rematch', {}, black.token)).json.waiting, true);
  assert.equal((await api(path + '/rematch', {}, white.token)).json.state.turns.length, 0);
  assert.equal((await api(path + '/act', move, black.token)).status, 409);
});

test('two local identities are isolated and native bot plays a legal turn', async t => {
  const { api, base } = await withServer(t);
  assert.equal((await api('/api/session', { mode: 'local' }, null, { origin: 'https://bad.invalid' })).status, 403);
  const { get } = await import('node:http');
  const wrongHost = await new Promise((resolve, reject) => {
    get(base + '/api/session', { headers: { host: 'example.invalid' } }, response => {
      response.resume();
      resolve(response.statusCode);
    }).on('error', reject);
  });
  assert.equal(wrongHost, 403);
  const { json: a } = await api('/api/session', { mode: 'local', fen: 'B:BK14:W10,11,18,19' });
  const { json: b } = await api('/api/session', { mode: 'local' });
  const path = '/api/session/' + a.id;
  assert.equal((await api(path + '/state', undefined, b.token)).status, 401);
  assert.equal(a.state.legal.length, 2);
  const study = await api(path + '/study', { op: 'analyze', millis: 20, nodes: 1000, depth: 4 }, a.token);
  assert.equal(study.status, 200);
  assert.ok(a.state.legal.some(turn => turn.text === study.json.best.text));
  const bot = await api(path + '/study', { op: 'bot', revision: 0, millis: 20, nodes: 1000, depth: 4, command_id: randomUUID() }, a.token);
  assert.equal(bot.status, 200);
  assert.equal(bot.json.state.outcome.reason, 'elimination');
  const takeback = await api(path + '/act', { revision: bot.json.state.revision, actor: 'White', command_id: randomUUID(), command: { kind: 'takeback' } }, a.token);
  assert.equal(takeback.status, 200);
  assert.equal(takeback.json.state.fen, a.state.fen);
  assert.equal(takeback.json.state.turns.length, 0);
});

test('a stalled upload leaves independent authenticated sessions responsive', async t => {
  const { api, base } = await withServer(t);
  const { request } = await import('node:http');
  const stalled = request(base + '/api/session', { method: 'POST', headers: { 'content-type': 'application/json', 'content-length': 80 } });
  stalled.on('error', () => {});
  t.after(() => stalled.destroy());
  stalled.write('{"mode":');
  const ready = await api('/api/session', { mode: 'local' });
  assert.equal(ready.status, 201);
  assert.equal((await api('/api/session/' + ready.json.id + '/state', undefined, ready.json.token)).json.state.legal.length, 7);
  stalled.destroy();
});

const key = 'crownline-game';
const study = { role: 'Local', mode: 'study' };
const initial = { pdn: '*', policy: 'study', turns: [] };
const afterMove = { ...initial, pdn: '1. 9-14 *', turns: [{ text: '9-14' }] };

function makeStorage() {
  const data = new Map();
  return {
    getItem: id => data.get(id) ?? null,
    setItem: (id, value) => data.set(id, value),
    removeItem: id => data.delete(id),
  };
}

test('undoing the only move clears the saved position used by a fresh tab', () => {
  const storage = makeStorage();
  persistLocalGame(storage, study, afterMove);
  assert.deepEqual(JSON.parse(storage.getItem(key)), {
    pdn: afterMove.pdn, mode: 'study', policy: 'study',
  });
  persistLocalGame(storage, study, initial, afterMove);
  assert.equal(storage.getItem(key), null);
});

test('finishing an untimed game clears only its own resumable position', () => {
  const storage = makeStorage();
  const complete = { ...afterMove, pdn: '1. 9-14 1-0', outcome: '1-0' };
  persistLocalGame(storage, study, afterMove);
  persistLocalGame(storage, study, complete, afterMove);
  assert.equal(storage.getItem(key), null);

  const other = { ...afterMove, pdn: '1. 10-14 *' };
  persistLocalGame(storage, study, other);
  persistLocalGame(storage, study, complete, afterMove);
  assert.equal(JSON.parse(storage.getItem(key)).pdn, other.pdn);
});

test('remote and timed snapshots do not replace an unrelated local save', () => {
  const storage = makeStorage();
  persistLocalGame(storage, study, afterMove);
  const original = storage.getItem(key);
  persistLocalGame(storage, { role: 'Black', mode: 'room' }, initial);
  persistLocalGame(storage, { role: 'Black', mode: 'room' }, afterMove);
  persistLocalGame(storage, study, { ...initial, clock: {} });
  persistLocalGame(storage, study, { ...afterMove, clock: {} });
  assert.equal(storage.getItem(key), original);
});

test('opening the initial board does not erase a save before it is restored', () => {
  const storage = makeStorage();
  persistLocalGame(storage, study, afterMove);
  const original = storage.getItem(key);
  persistLocalGame(storage, study, initial);
  assert.equal(storage.getItem(key), original);
});

test('takeback does not clear a different game saved in another tab', () => {
  const storage = makeStorage();
  const other = { ...afterMove, pdn: '1. 10-14 *' };
  persistLocalGame(storage, study, other);
  persistLocalGame(storage, study, initial, afterMove);
  assert.equal(JSON.parse(storage.getItem(key)).pdn, other.pdn);
});

test('live takeback updates the resume cache from the engine snapshot', async t => {
  const { api, base } = await withServer(t);
  const module = await fetch(base + '/local-game.mjs');
  assert.equal(module.status, 200);
  assert.match(module.headers.get('content-type'), /^text\/javascript/);
  const { json: session } = await api('/api/session', { mode: 'local', policy: 'study' });
  const state = session.state;
  const storage = makeStorage();
  const local = { ...session, mode: 'study' };
  const path = '/api/session/' + session.id + '/act';
  const play = await api(path, {
    revision: state.revision, actor: state.side, command_id: randomUUID(),
    command: { kind: 'move', turn: state.legal[0].text },
  }, session.token);
  assert.equal(play.status, 200);
  assert.equal(play.json.state.turns.length, 1);
  persistLocalGame(storage, local, play.json.state, state);
  assert.equal(JSON.parse(storage.getItem(key)).pdn, play.json.state.pdn);
  const undo = await api(path, {
    revision: play.json.state.revision, actor: play.json.state.side, command_id: randomUUID(),
    command: { kind: 'takeback' },
  }, session.token);
  assert.equal(undo.status, 200);
  assert.equal(undo.json.state.fen, state.fen);
  assert.equal(undo.json.state.turns.length, 0);
  persistLocalGame(storage, local, undo.json.state, play.json.state);
  assert.equal(storage.getItem(key), null);
});
