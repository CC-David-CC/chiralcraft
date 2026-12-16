import {test} from 'node:test';
import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {runInNewContext} from 'node:vm';

async function setup() {
  const source = await readFile(new URL('./native/editor.mjs', import.meta.url), 'utf8');
  const view = {};
  const state = {tab:1, xml:'<CDXML/>', saved:[]};
  const editor = {
    start_editor() {},
    project_identity:() => state.tab,
    project_xml:() => state.xml,
    project_saved:name => state.saved.push(name),
  };
  const body = source.replace(/^import init, .*;\n/, '');
  await runInNewContext('(async () => {' + body + '})()', {
    window:view, document:{querySelector() {}}, TextEncoder, editor, init() {},
  });
  return {bridge:view.wasmBindings, state};
}

test('only the acknowledged filename becomes the caption, once', async () => {
  const {bridge, state} = await setup();
  const {revision, bytes} = bridge.project_snapshot();
  assert.equal(new TextDecoder().decode(bytes), state.xml);
  assert.deepEqual(state.saved, []);
  assert.equal(bridge.project_saved(revision, 'Carbon dioxide.cdxml'), true);
  assert.equal(bridge.project_saved(revision, 'Wrong.cdxml'), false);
  assert.deepEqual(state.saved, ['Carbon dioxide.cdxml']);
});

test('a superseded snapshot of identical bytes cannot rename the document', async () => {
  const {bridge, state} = await setup();
  const first = bridge.project_snapshot();
  const last = bridge.project_snapshot();
  assert.equal(bridge.project_saved(first.revision, 'Old.cdxml'), false);
  assert.equal(bridge.project_saved(last.revision, 'New.cdxml'), true);
  assert.deepEqual(state.saved, ['New.cdxml']);
});

for (const [reason, change] of [
  ['tab switch', s => {s.tab++;}],
  ['new edit', s => {s.xml = '<CDXML Name="changed"/>';}],
]) test(reason + ' during save retains original caption and dirty state', async () => {
  const {bridge, state} = await setup();
  const snapshot = bridge.project_snapshot();
  change(state);
  assert.equal(bridge.project_saved(snapshot.revision, 'Stale.cdxml'), false);
  assert.deepEqual(state.saved, []);
});

test('reject absent filenames and directory paths', async () => {
  const {bridge, state} = await setup();
  for (const name of [undefined, '', ' ', '/x', 'x\\y', 'x\ny']) {
    assert.equal(bridge.project_saved(bridge.project_snapshot().revision, name), false);
  }
  assert.deepEqual(state.saved, []);
});
