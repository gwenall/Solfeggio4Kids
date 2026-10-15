/** Prepare a screenshot of the built UI using real CLI output, without a Tauri runtime.
 * The temporary IPC adapter returns the score generated below; notation is never mocked.
 * Run `npm run screenshot:prepare`, then the Chromium command it prints.
 */
import { execFile } from 'node:child_process';
import { promisify } from 'node:util';
const execute = promisify(execFile);
import { readFileSync, writeFileSync, mkdtempSync, cpSync } from 'node:fs';
import { resolve, join } from 'node:path';
import { tmpdir } from 'node:os';
import { pathToFileURL } from 'node:url';

const root = resolve(import.meta.dirname, '../..');
const appearance = process.env.SOLFEGGIO4KIDS_SCREENSHOT_APPEARANCE || 'dark';
if (!['light', 'dark'].includes(appearance)) throw new Error('Screenshot appearance must be light or dark');
const directory = mkdtempSync(join(tmpdir(), 'solfeggio4kids-screenshot-'));
const cli = process.env.SOLFEGGIO4KIDS_CLI || join(root, 'target/debug/solfeggio4kids');
const env = { ...process.env, XDG_CONFIG_HOME: join(directory, 'config') };
const run = async (args) => (await execute(cli, args, { encoding: 'utf8', env, maxBuffer: 32 * 1024 * 1024 })).stdout;
const fixture = join(root, 'tests/fixtures/baa-baa-black-sheep-reference.mid');
await run(['profiles', 'export', 'first-steps', join(directory, 'profile.toml')]);
const settings = JSON.parse((await execute('python3', ['-c', 'import json,sys,tomllib; print(json.dumps(tomllib.load(open(sys.argv[1],"rb"))))', join(directory, 'profile.toml')], { encoding: 'utf8' })).stdout);
// This is a saved, validated per-song layout: three measures per line, one page.
settings.layout.measures_per_system = 3;
settings.layout.staff_spacing = 6;
settings.layout.show_title = true;
settings.recent_files = [fixture];
writeFileSync(join(directory, 'layout.toml'), '[layout]\nmeasures_per_system = 3\nstaff_spacing = 6.0\n');
await run(['convert', fixture, '--profile', 'first-steps', '--title', 'Baa Baa Black Sheep', '--song-overrides', join(directory, 'layout.toml'), '--output', join(directory, 'score.pdf'), '--also-svg', '--report', join(directory, 'score.json')]);
const report = JSON.parse(readFileSync(join(directory, 'score.json'), 'utf8'));
const midi = JSON.parse(await run(['inspect', fixture]));
const spellings = {};
for (const part of report.score.parts) for (const staff of part.staves)
  for (const measure of staff.measures) for (const voice of measure.voices)
    for (const event of voice.events) for (const note of event.kind.Chord || []) spellings[String(note.id)] = note.pitch;
const shapes = [...JSON.parse(readFileSync(join(root, 'resources/shapes/registry.json'), 'utf8')), ...(settings.custom_shapes || [])];
const payload = {
  bootstrap: { settings, defaults: structuredClone(settings), shapes, profiles: ['original-piano', 'first-steps', 'beginner', 'compact'] },
  opened: { path: fixture, tracks: midi.tracks, warnings: midi.warnings, options: { title: 'Baa Baa Black Sheep', tracks: [], assignments: {} } },
  preview: { key: 1, pages: [readFileSync(join(directory, 'score.svg'), 'utf8')], timing: report.timing, spellings, warnings: report.score.warnings, staves: report.score.parts[0].staves.length, measures: report.score.parts[0].staves[0].measures.length, engraving_warnings: [] },
};
cpSync(join(root, 'desktop/dist'), join(directory, 'ui'), { recursive: true });
const bridge = `<script>
const data=${JSON.stringify(payload).replaceAll('<', '\\u003c')};
const appearance=${JSON.stringify(appearance)};
const callbacks=new Map(), listeners=new Map();let callbackId=0;
window.__TAURI_EVENT_PLUGIN_INTERNALS__={unregisterListener:(_event,id)=>callbacks.delete(id)};
window.__TAURI_INTERNALS__={
  metadata:{currentWindow:{label:'main'}},
  transformCallback:callback=>{callbacks.set(++callbackId,callback);return callbackId;},
  invoke:async(command,args={})=>{
    if(command==='system_appearance'||command==='plugin:window|theme')return appearance;
    if(command==='plugin:event|listen'){listeners.set(args.event,args.handler);return args.handler;}
    if(command==='plugin:event|unlisten')return;
    if(command==='bootstrap')return data.bootstrap;
    if(command==='plugin:dialog|open')return data.opened.path;
    if(command==='open_midi')return data.opened;
    if(command==='render_document')return data.preview;
    if(command==='save_settings')return;
    throw new Error('Unsupported screenshot IPC '+command);
  }
};
const ready=setInterval(()=>{const button=[...document.querySelectorAll('button')].find(b=>b.textContent.includes('Open your first MIDI'));if(button&&!button.disabled){clearInterval(ready);button.click();}},20);
</script>`;
const html = readFileSync(join(directory, 'ui/index.html'), 'utf8').replace('<script type="module"', bridge + '<script type="module"');
writeFileSync(join(directory, 'ui/index.html'), html);
console.log(`Prepared the real built UI and vector score in ${directory}.`);
console.log('Capture with:');
console.log(`chromium --headless --no-sandbox --disable-gpu --allow-file-access-from-files --hide-scrollbars --no-first-run --force-device-scale-factor=1 --window-size=1600,1100 --virtual-time-budget=12000 ${appearance === 'dark' ? '--force-dark-mode ' : ''}--screenshot="${join(root, `docs/images/solfeggio4kids-desktop-${appearance}.png`)}" "${pathToFileURL(join(directory, 'ui/index.html')).href}"`);
