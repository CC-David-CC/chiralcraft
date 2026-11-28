import {mountBinaryStudio} from './binary-studio.mjs';
export function mount(host) {
  return mountBinaryStudio(host, {
    name:'ChiralCraft', extension:'.cdxml', openExtensions:['.cdxml'], multipleProjects:true, sourceArchive:'./legal/source.zip',
    fileExport:{label:'Export SVG', title:'Export structure drawing', extension:'.svg',
      mime:'image/svg+xml', take:'export_drawing', direct:true},
  });
}
