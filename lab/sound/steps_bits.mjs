// S12: the bits of 3,000 steps from WebAssembly against the native ones: node steps_bits.mjs
import fs from 'node:fs';
import { execFileSync } from 'node:child_process';
const at = (p) => new URL(`steps/target/${p}`, import.meta.url);
const { step_bits } = (await WebAssembly.instantiate(fs.readFileSync(at('wasm32-unknown-unknown/release/steps.wasm')))).instance.exports;
const native = execFileSync(at('release/steps').pathname, ['bits', '3000'], { encoding: 'utf8' }).trim().split('\n');
const f = Math.fround;
let same = 0;
native.forEach((h, k) => { if ((step_bits(k % 6, f(f(0.5) + f(f(k % 37) * f(0.2))), 1, k) >>> 0).toString(16).padStart(8, '0') === h) same++; });
console.log(`${same} of ${native.length} steps have the same bits in WebAssembly`);
