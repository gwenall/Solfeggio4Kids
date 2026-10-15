/** Browser interaction tests use real Rust CLI conversions behind an IPC adapter.
 * Native file dialogs are replaced by controlled fixture paths. No musical output is mocked.
 */
import { test, expect, type Page } from '@playwright/test';
import { execFileSync } from 'node:child_process';
import { readFileSync, writeFileSync, mkdtempSync, readdirSync, copyFileSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { resolve, join } from 'node:path';
import { pathToFileURL } from 'node:url';
const root = resolve(import.meta.dirname, '../../..');
const cli = process.env.SOLFEGGIO4KIDS_CLI || join(root, 'target/debug/solfeggio4kids');
const shapes = JSON.parse(readFileSync(join(root, 'resources/shapes/registry.json'), 'utf8'));
function run(args: string[], dir: string) {
  return execFileSync(cli, args, { encoding: 'utf8', env: { ...process.env, XDG_CONFIG_HOME: join(dir, 'config') }, maxBuffer: 32 * 1024 * 1024 });
}
function toml(object: Record<string, any>, prefix = ''): string {
  let text = prefix ? `[${prefix}]\n` : '';
  const children: [string, any][] = [];
  for (const [key, value] of Object.entries(object)) {
    if (value === null || value === undefined) continue;
    if (typeof value === 'object' && !Array.isArray(value)) children.push([key, value]);
    else text += `${JSON.stringify(key)} = ${JSON.stringify(value)}\n`;
  }
  for (const [key, value] of children) text += '\n' + toml(value, prefix ? `${prefix}.${JSON.stringify(key)}` : JSON.stringify(key));
  return text;
}
async function harness(page: Page, dir: string, fixture: string) {
  run(['defaults', '--output', join(dir, 'defaults.json')], dir);
  const defaults = JSON.parse(readFileSync(join(dir, 'defaults.json'), 'utf8'));
  let settings = structuredClone(defaults), documentPath = join(root, 'tests/fixtures', fixture + '.mid');
  let cache: { key: number; paths: string[]; base: string } | undefined;
  const songOptions = new Map<string, any>();
  const calls: { command: string; args: any }[] = [];
  await page.exposeFunction('solfeggioTestInvoke', async (command: string, args: any = {}) => {
    calls.push({ command, args });
    switch (command) {
      case 'bootstrap': return { settings, defaults, shapes, profiles: ['original-piano','beginner','compact'] };
      case 'system_appearance': return null;
      case 'plugin:dialog|open': return documentPath;
      case 'plugin:dialog|save': return join(dir, args.options.defaultPath);
      case 'save_settings': {
        const path = join(dir, 'settings.toml'); writeFileSync(path, toml(args.settings)); run(['profiles','validate',path],dir); settings = structuredClone(args.settings); return;
      }
      case 'open_midi': {
        documentPath = args.path; const midi = JSON.parse(run(['inspect',documentPath],dir));
        return { path: documentPath, tracks: midi.tracks, warnings: midi.warnings, options: songOptions.get(documentPath) || { tracks: [], assignments: {} } };
      }
      case 'render_document': {
        const config = join(dir, 'render.toml'), corrections = join(dir, 'corrections.json');
        writeFileSync(config,toml(args.settings)); writeFileSync(corrections,JSON.stringify(args.options));
        const base = join(dir, `score-${args.request}`);
        run(['convert',documentPath,'--config',config,'--corrections',corrections,'--output',base+'.pdf','--also-svg','--report',base+'.json'],dir);
        const result = JSON.parse(readFileSync(base+'.json','utf8'));
        songOptions.set(documentPath, structuredClone(args.options));
        const paths = readdirSync(dir).filter(n => n.startsWith(`score-${args.request}`) && n.endsWith('.svg')).sort().map(n=>join(dir,n));
        cache = { key: args.request, paths, base };
        const spellings: Record<string, any> = {};
        for (const part of result.score.parts) for (const staff of part.staves)
          for (const measure of staff.measures) for (const voice of measure.voices)
            for (const event of voice.events) for (const note of event.kind.Chord || []) spellings[String(note.id)] = note.pitch;
        return { spellings, key: args.request, pages: paths.map(p=>readFileSync(p,'utf8')), timing: result.timing, warnings: result.score.warnings, staves: result.score.parts[0].staves.length, measures: result.score.parts[0].staves[0].measures.length, engraving_warnings: [] };
      }
      case 'export_document': {
        if (!cache || cache.key !== args.key) throw new Error('Stale preview');
        copyFileSync(cache.base+'.pdf',args.path); return [args.path];
      }
      default: throw new Error('Unexpected IPC command '+command);
    }
  });
  await page.addInitScript(() => {
    (window as any).__TAURI_INTERNALS__ = { invoke: (command: string, args: unknown) => (window as any).solfeggioTestInvoke(command,args) };
  });
  await page.goto(pathToFileURL(join(root,'desktop/dist/index.html')).href);
  return { calls, defaults, settings: () => settings };
}
async function ready(page: Page) {
  await expect(page.getByRole('button',{name:'↓ Export PDF',exact:true})).toBeEnabled({timeout:60_000});
}
test('melody, live colour and shape edits, names, cancel, saved settings and vector export', async ({ page }) => {
  const dir = mkdtempSync(join(tmpdir(),'solfeggio4kids-ui-'));
  try {
    const h = await harness(page,dir,'baa-baa-black-sheep');
    await page.getByRole('button',{name:'Open your first MIDI'}).click(); await ready(page);
    await expect(page.locator('.paper [data-note-id]')).not.toHaveCount(0);
    await page.getByRole('button',{name:'Settings',exact:true}).click();
    await page.getByRole('textbox',{name:'Do hexadecimal colour'}).fill('#12AB34');
    await expect.poll(()=>h.calls.filter(c=>c.command==='render_document').at(-1)?.args.settings.notes.colors.C).toBe('#12AB34');
    await page.getByLabel('Note names', {exact:true}).selectOption('letters');
    await page.getByRole('button',{name:'Octave shapes',exact:true}).click();
    await page.locator('.octave-strip button').nth(5).click();
    await page.locator('.shape-gallery button').filter({hasText:'triangle up'}).first().click();
    await page.getByRole('button',{name:'Save settings',exact:true}).click(); await ready(page);
    expect(h.settings().notes.colors.C).toBe('#12AB34');expect(h.settings().octaves.shapes['5']).toBe('triangle_up');expect(h.settings().notation.naming).toBe('letters');
    await page.getByRole('button',{name:'Settings',exact:true}).click();
    await page.getByRole('button',{name:'Notes & colours',exact:true}).click();
    await page.getByRole('textbox',{name:'Do hexadecimal colour'}).fill('#FF0000');
    await page.getByRole('button',{name:'Cancel',exact:true}).click(); await ready(page);
    await page.getByRole('button',{name:'↓ Export PDF',exact:true}).click();
    await expect(page.getByText('Saved baa-baa-black-sheep.pdf.')).toBeVisible();
    expect(readFileSync(join(dir,'baa-baa-black-sheep.pdf')).subarray(0,5).toString()).toBe('%PDF-');
    await page.screenshot({path:join(root,'tests/artifacts/desktop-melody.png')});
    await page.reload(); await page.getByRole('button',{name:'Settings',exact:true}).click();
    await expect(page.getByRole('textbox',{name:'Do hexadecimal colour'})).toHaveValue('#12AB34');
  } finally { rmSync(dir,{recursive:true,force:true}); }
});
test('duration editor replaces a source note with a half note and preserves independent corrections', async ({ page }) => {
  const dir = mkdtempSync(join(tmpdir(),'solfeggio4kids-ui-'));
  try {
    const h = await harness(page,dir,'baa-baa-black-sheep');
    await page.getByRole('button',{name:'Open your first MIDI'}).click(); await ready(page);
    await page.locator('.paper [data-note-id="0"]').first().click();
    await page.getByLabel('Voice',{exact:true}).selectOption('2'); await ready(page);
    await page.getByLabel('Duration',{exact:true}).selectOption('half'); await ready(page);
    const render = h.calls.filter(c=>c.command==='render_document').at(-1)!;
    expect(render.args.options.durations['0']).toEqual({value:'half',dots:0});
    expect(render.args.options.assignments['0'].voice).toBe(2);
    const report = JSON.parse(readFileSync(join(dir,`score-${render.args.request}.json`),'utf8'));
    const timing = report.timing.find((n:any)=>n.id===0);
    expect(timing.end-timing.start).toBe(1920);
    const events = report.score.parts.flatMap((p:any)=>p.staves).flatMap((s:any)=>s.measures).flatMap((m:any)=>m.voices).flatMap((v:any)=>v.events).filter((e:any)=>e.kind.Chord?.some((n:any)=>n.id===0));
    expect(events).toHaveLength(1);
    expect(events[0].duration).toEqual({denominator:2,dots:0,tuplet:null});
    await page.getByRole('button',{name:'Restore automatic hand / voice',exact:true}).click(); await ready(page);
    expect(h.calls.filter(c=>c.command==='render_document').at(-1)!.args.options.durations['0'].value).toBe('half');
    await page.reload();
    await page.getByRole('button',{name:'Open your first MIDI'}).click(); await ready(page);
    await page.locator('.paper [data-note-id="0"]').first().click();
    await expect(page.getByLabel('Duration',{exact:true})).toHaveValue('half');
    await page.getByLabel('Voice',{exact:true}).selectOption('2'); await ready(page);
    await page.getByRole('button',{name:'Restore automatic duration',exact:true}).click(); await ready(page);
    const reset = h.calls.filter(c=>c.command==='render_document').at(-1)!.args.options;
    expect(reset.durations).toEqual({}); expect(reset.assignments['0'].voice).toBe(2);
    await page.getByLabel('Duration',{exact:true}).selectOption('half'); await ready(page);
    await page.getByLabel('Dots',{exact:true}).selectOption('1'); await ready(page);
    expect(h.calls.filter(c=>c.command==='render_document').at(-1)!.args.options.durations['0']).toEqual({value:'half',dots:1});
  } finally { rmSync(dir,{recursive:true,force:true}); }
});
test('grand staff, selectable source notes and manual hand/voice corrections', async ({ page }) => {
  const dir = mkdtempSync(join(tmpdir(),'solfeggio4kids-ui-'));
  try {
    const h = await harness(page,dir,'cross-hands');
    await page.getByRole('button',{name:'Open your first MIDI'}).click(); await ready(page);
    await expect(page.getByText('1 measures · Piano grand staff')).toBeVisible();
    await page.locator('.paper [data-note-id="1"]').first().click();
    await expect(page.getByRole('heading',{name:'Note inspector'})).toBeVisible();
    await page.getByLabel('Hand / staff').selectOption('right');await ready(page);
    await page.getByLabel('Voice',{exact:true}).selectOption('3');await ready(page);
    const correction = h.calls.filter(c=>c.command==='render_document').at(-1)?.args.options.assignments['1'];
    expect(correction).toEqual({hand:'right',voice:3});
    await page.screenshot({path:join(root,'tests/artifacts/desktop-grand-staff.png')});
  } finally {rmSync(dir,{recursive:true,force:true});}
});
