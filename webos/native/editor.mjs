import init, * as editor from './engine.js';

try {
  await init();
  await editor.start_editor(document.querySelector('canvas'));
  let lastSnapshot;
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
      lastSnapshot = editor.project_xml();
      return {bytes:encoder.encode(lastSnapshot), revision:String(editor.project_identity())};
    },
    project_saved(id) {
      if (String(editor.project_identity()) !== id || editor.project_xml() !== lastSnapshot) return false;
      editor.project_saved();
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
