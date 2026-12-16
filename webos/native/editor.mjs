import init, * as editor from './engine.js';

try {
  await init();
  await editor.start_editor(document.querySelector('canvas'));
  let pending;
  let serial = 0;
  const encoder = new TextEncoder();
  window.wasmBindings = {
    workspace_ready:() => true,
    project_identity:editor.project_identity,
    project_dirty:editor.project_dirty,
    workspace_dirty:editor.workspace_dirty,
    take_file_request:editor.take_file_request,
    open_project(name, bytes) {
      editor.open_cdxml(name, new TextDecoder('utf-8', {fatal:true}).decode(bytes));
      return true;
    },
    project_snapshot() {
      const xml = editor.project_xml();
      const revision = String(++serial);
      pending = {xml, revision, tab:editor.project_identity()};
      return {bytes:encoder.encode(xml), revision};
    },
    project_saved(revision, name) {
      if (!pending || pending.revision !== revision) return false;
      const saved = pending;
      pending = undefined;
      if (typeof name !== 'string' || !name.trim() || /[/\\\x00-\x1f]/.test(name) ||
          editor.project_identity() !== saved.tab || editor.project_xml() !== saved.xml) return false;
      editor.project_saved(name);
      return true;
    },
    export_drawing:() => ({name:'Structure.svg', bytes:encoder.encode(editor.export_svg())}),
  };
} catch (error) {
  const status = document.createElement('p');
  status.dataset.startError = '';
  status.textContent = String(error);
  document.body.replaceChildren(status);
}
