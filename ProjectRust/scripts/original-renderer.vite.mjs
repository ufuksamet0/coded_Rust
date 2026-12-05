// Read-only baseline build of the original renderer. All outputs stay in ProjectRust.
import {defineConfig} from '../../packages/desktop/node_modules/vite/dist/node/index.js';
import {fileURLToPath} from 'node:url';
const root=fileURLToPath(new URL('../../packages/desktop/src/renderer/',import.meta.url));
const core=fileURLToPath(new URL('../../packages/core/src/',import.meta.url));
const output=fileURLToPath(new URL('../test-data/original-renderer/',import.meta.url));
export default defineConfig({
  root,base:'./',esbuild:{jsx:'automatic'},
  resolve:{alias:[{find:/^@coded\/core$/,replacement:core+'index.ts'},{find:/^@coded\/core\/(.*)\.js$/,replacement:core+'$1.ts'}]},
  build:{outDir:output,emptyOutDir:true},
});
