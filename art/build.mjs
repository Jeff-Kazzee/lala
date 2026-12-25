// Paints ui/scene.js. Run it after changing paint.mjs: node art/build.mjs
import { scene, defs, boat } from "./paint.mjs";
import { writeFileSync } from "node:fs";
const out = new URL("../ui/scene.js", import.meta.url);
writeFileSync(out, `// Painted by art/build.mjs. Change art/paint.mjs, not this.\nexport const scene = ${JSON.stringify(defs + scene)};\nexport const boat = ${JSON.stringify(boat())};\n`);
