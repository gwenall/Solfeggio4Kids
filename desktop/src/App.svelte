<script lang="ts">
  import { onMount, onDestroy, tick } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';
  import { open, save } from '@tauri-apps/plugin-dialog';
  import ShapeIcon from './ShapeIcon.svelte';
  import { NOTES, SOLFEGE, NOTE_VALUES, withNoteDuration, displayNote, profileFilename, fileName, type Settings, type Shape, type Opened, type Options, type Preview, type Timing, type Hand, type NoteValue } from './types';

  let settings: Settings | null = null;
  let defaults: Settings | null = null;
  let builtins: Shape[] = [];
  let shapes: Shape[] = [];
  let profiles: string[] = [];
  let profileId = 'original-piano';
  let opened: Opened | null = null;
  let options: Options = { tracks: [], assignments: {} };
  let preview: Preview | null = null;
  let busy = false;
  let pending = false;
  let error = '';
  let notice = '';
  let page = 0;
  let zoom = 1;
  let viewportWidth = 1000;
  let viewportHeight = 600;
  let fit: 'page' | 'width' | 'custom' = 'page';
  let settingsOpen = false;
  let settingsSnapshot: Settings | null = null;
  let profileSnapshot = 'original-piano';
  let tab = 'Notes & colours';
  let selectedOctave = '4';
  let inspector = false;
  let warningsOpen = true;
  let selectedNote: number | null = null;
  let noteFilter = '';
  let notePage = 0;
  let profileName = '';
  let profileAction: 'create' | 'duplicate' | 'rename' = 'create';
  let lastQueued = '';
  let rendering = false;
  let request = 0;
  let renderTimer: ReturnType<typeof setTimeout>;
  let destroyed = false;
  let noteRows: Timing[] = [];
  let filteredNotes: Timing[] = [];
  let activeNote: Timing | undefined;

  onMount(async () => {
    try {
      const data = await invoke<{settings: Settings; defaults: Settings; shapes: Shape[]; profiles: string[]}>('bootstrap');
      settings = data.settings; defaults = data.defaults;
      builtins = data.shapes.filter(s => !settings!.custom_shapes.some(c => c.id === s.id));
      profiles = data.profiles;
      const initialProfile = profileFilename(settings.profile);
      if (profiles.includes(initialProfile)) profileId = initialProfile;
    } catch (e) { error = 'Could not start Solfeggio4Kids. ' + String(e); }
  });
  onDestroy(() => { destroyed = true; clearTimeout(renderTimer); });
  $: shapes = [...builtins, ...(settings?.custom_shapes || [])];
  $: signature = settings && opened ? JSON.stringify({ settings, options, path: opened.path }) : '';
  $: if (signature && signature !== lastQueued) {
    lastQueued = signature; pending = true;
    clearTimeout(renderTimer);
    renderTimer = setTimeout(() => refresh(signature), 350);
  }
  $: filteredNotes = (preview?.timing || []).filter(n => !noteFilter || `${n.id} ${displayNote(n.midi, settings?.notation.naming || 'solfege', preview?.spellings?.[String(n.id)])}`.toLowerCase().includes(noteFilter.toLowerCase()));
  $: noteRows = filteredNotes.slice(notePage * 60, notePage * 60 + 60);
  $: activeNote = preview?.timing.find(n => n.id === selectedNote);
  $: pageAspect = preview ? svgAspect(preview.pages[page]) : 1.414;
  $: paperWidth = fit === 'custom' ? zoom * 950 : fit === 'width' ? viewportWidth - 70 : Math.min(viewportWidth - 70, (viewportHeight - 60) * pageAspect);
  $: canExport = !!preview && !pending && !busy;
  $: currentWarnings = preview?.warnings || opened?.warnings || [];

  function svgAspect(svg: string): number {
    const width = Number(svg.match(/width="([\d.]+)mm"/)?.[1]);
    const height = Number(svg.match(/height="([\d.]+)mm"/)?.[1]);
    return width > 0 && height > 0 ? width / height : 1.414;
  }
  async function refresh(snapshot: string) {
    if (rendering || destroyed) return;
    rendering = true; pending = true; error = '';
    try {
      const data = JSON.parse(snapshot);
      const result = await invoke<Preview>('render_document', { settings: data.settings, options: data.options, request: ++request });
      if (snapshot === lastQueued && !destroyed) { preview = result; page = Math.min(page, result.pages.length - 1); }
    } catch (e) { if (snapshot === lastQueued) error = String(e); }
    finally {
      rendering = false;
      if (lastQueued !== snapshot && lastQueued && !destroyed) { renderTimer = setTimeout(() => refresh(lastQueued), 50); }
      else pending = false;
    }
  }
  async function openMidi(path?: string) {
    try {
      if (!path) {
        const choice = await open({ multiple: false, filters: [{ name: 'MIDI music', extensions: ['mid', 'midi'] }] });
        if (typeof choice !== 'string') return;
        path = choice;
      }
      busy = true; error = ''; notice = '';
      const result = await invoke<Opened>('open_midi', { path });
      preview = null; opened = null; lastQueued = ''; clearTimeout(renderTimer);
      options = result.options; opened = result; page = 0; selectedNote = null; notePage = 0;
      if (settings) {
        settings.recent_files = [path, ...settings.recent_files.filter(p => p !== path)].slice(0, 12);
        await invoke('save_settings', { settings });
      }
    } catch (e) { error = String(e); }
    finally { busy = false; }
  }
  async function exportScore(format: 'pdf' | 'svg' | 'musicxml') {
    if (!preview || !opened || !canExport) return;
    try {
      const path = await save({ defaultPath: fileName(opened.path).replace(/\.midi?$/i, '') + '.' + format, filters: [{ name: format.toUpperCase(), extensions: [format] }] });
      if (!path) return;
      const paths = await invoke<string[]>('export_document', { path, format, key: preview.key });
      notice = `Saved ${paths.length > 1 ? paths.length + ' SVG pages' : fileName(paths[0])}.`;
    } catch (e) { error = String(e); }
  }
  async function printScore() {
    if (!preview) return;
    try { await invoke('print_document', { key: preview.key }); notice = 'Your PDF viewer is opening. Choose Print there; use Actual size for predictable dimensions.'; }
    catch (e) { error = String(e); }
  }
  async function openSettings() {
    if (settings) { settingsSnapshot = structuredClone(settings); profileSnapshot = profileId; settingsOpen = true; await tick(); document.querySelector<HTMLDialogElement>('.settings-window')?.focus(); }
  }
  function dialogKeys(e: KeyboardEvent) {
    if (!settingsOpen) return;
    if (e.key === 'Escape') { e.preventDefault(); cancelSettings(); }
    if (e.key === 'Tab') {
      const nodes = Array.from(document.querySelectorAll<HTMLElement>('.settings-window button:not(:disabled), .settings-window input, .settings-window select'));
      const first = nodes[0], last = nodes[nodes.length - 1];
      if (e.shiftKey && (document.activeElement === first || document.activeElement?.tagName === 'DIALOG')) { e.preventDefault(); last?.focus(); }
      else if (!e.shiftKey && document.activeElement === last) { e.preventDefault(); first?.focus(); }
    }
  }
  async function saveCurrentProfile() {
    try { profiles = await invoke<string[]>('save_profile', { name: profileId, settings, previous: profileId }); notice = 'Current profile saved.'; }
    catch (e) { error = String(e); }
  }
  async function saveSettings() {
    try { await invoke('save_settings', { settings }); settingsOpen = false; notice = 'Your settings have been saved.'; }
    catch (e) { error = String(e); }
  }
  function cancelSettings() { if (settingsSnapshot) settings = structuredClone(settingsSnapshot); profileId = profileSnapshot; settingsOpen = false; error = ''; }
  function resetSettings() {
    if (defaults && settings) { const recent = settings.recent_files; settings = structuredClone(defaults); settings.recent_files = recent; }
  }
  async function selectProfile(name: string) {
    try {
      const result = await invoke<Settings>('load_profile', { name });
      if (settings) result.recent_files = settings.recent_files;
      settings = result; profileId = name; error = '';
    } catch (e) { error = String(e); }
  }
  async function importProfile() {
    try {
      const path = await open({ multiple: false, filters: [{ name: 'Solfeggio4Kids profile', extensions: ['toml'] }] });
      if (typeof path !== 'string') return;
      const result = await invoke<Settings>('import_profile', { path });
      result.recent_files = settings?.recent_files || []; settings = result;
      notice = 'Profile imported. Save it to keep it in your profile list.';
    } catch (e) { error = String(e); }
  }
  async function exportProfile() {
    try {
      const path = await save({ defaultPath: profileFilename(settings?.profile || 'profile') + '.toml', filters: [{ name: 'Solfeggio4Kids profile', extensions: ['toml'] }] });
      if (path) { await invoke('export_profile', { path, settings }); notice = 'Profile exported.'; }
    } catch (e) { error = String(e); }
  }
  async function saveProfile() {
    if (!settings) return;
    const name = profileFilename(profileName || settings.profile);
    if (!name) { error = 'Enter a profile name containing letters or numbers.'; return; }
    try {
      const result = profileAction === 'create' && profileName ? structuredClone(defaults!) : structuredClone(settings);
      result.profile = profileName || settings.profile;
      result.recent_files = settings.recent_files;
      profiles = await invoke<string[]>('save_profile', { name, settings: result, previous: profileAction === 'rename' ? profileId : null });
      settings = result; profileId = name; profileName = ''; notice = 'Profile saved. Use Save settings to make it your startup profile.';
    } catch (e) { error = String(e); }
  }
  function toggleTrack(index: number) {
    if (!opened) return;
    const current = options.tracks.length ? [...options.tracks] : opened.tracks.filter(t => t.note_count > 0).map(t => t.index);
    const next = current.includes(index) ? current.filter(t => t !== index) : [...current, index];
    if (!next.length) { notice = 'Keep at least one track selected.'; return; }
    options = { ...options, tracks: next };
  }
  function assign(id: number, hand: Hand | null, voice: number | null) {
    options = { ...options, assignments: { ...options.assignments, [String(id)]: { hand, voice } } };
  }
  function resetAssignment(id: number) {
    const assignments = { ...options.assignments }; delete assignments[String(id)]; options = { ...options, assignments };
  }
  function setDuration(id: number, value: NoteValue | '') {
    options = withNoteDuration(options, id, value ? { value, dots: options.durations?.[String(id)]?.dots || 0 } : null);
  }
  function setDots(id: number, dots: number) {
    const duration = options.durations?.[String(id)];
    if (duration) options = withNoteDuration(options, id, { ...duration, dots });
  }
  function selectFromScore(event: MouseEvent | KeyboardEvent) {
    if (event instanceof KeyboardEvent && event.key !== 'Enter') return;
    const element = (event.target as Element).closest('[data-note-id]');
    if (element) { selectedNote = Number(element.getAttribute('data-note-id')); inspector = true; }
  }
  function changeZoom(delta: number) { zoom = Math.max(0.3, Math.min(3, zoom + delta)); fit = 'custom'; }
</script>

<svelte:window onkeydown={dialogKeys}/>
<svelte:head><title>{opened ? fileName(opened.path) + ' — ' : ''}Solfeggio4Kids</title></svelte:head>

<div class="app-shell">
  <header class="app-header">
    <div class="brand">
      <svg class="brand-mark" aria-hidden="true" viewBox="0 0 44 44"><rect width="44" height="44" rx="13" fill="#333050"/><path d="M14 29V15l18-4v14" fill="none" stroke="#fff8ec" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round"/><ellipse cx="10.5" cy="29" rx="5" ry="3.8" fill="#ee7775"/><rect x="24" y="21" width="9" height="8" rx="1.5" fill="#f3c86a"/><path d="M14 20l18-4" fill="none" stroke="#fff8ec" stroke-width="2.4"/></svg>
      <span class="brand-name">Solfeggio<span>4</span>Kids<small>A LITTLE COLOUR. A LOT OF MUSIC.</small></span>
    </div>
    <div class="header-right"><span class="studio-label">THE MUSIC STUDIO</span><span class="offline"><span></span> Offline by design</span><button class="quiet" onclick={openSettings} disabled={!settings}>⚙ <span>Settings</span></button></div>
  </header>
  <div class="workspace">
    <aside class="sidebar">
      <button class="primary open-button" onclick={() => openMidi()} disabled={busy || !settings}><span aria-hidden="true">＋</span> Open MIDI file</button>
      <div class="sidebar-section">
        <div class="eyebrow">01 · YOUR MUSIC</div>
        {#if opened}<div class="file-card"><span class="file-icon" aria-hidden="true">♫</span><div><strong>{fileName(opened.path)}</strong><small>{preview ? `${preview.measures} measures · ${preview.staves === 2 ? 'Piano grand staff' : 'Single staff'}` : 'Reading your music…'}</small></div></div>
        {:else}<p class="muted small">Open a .mid or .midi file to begin.</p>{/if}
        {#if settings}
          <label class="field">Notation mode<select bind:value={settings.notation.score_mode}><option value="auto">Automatic</option><option value="single">Single staff</option><option value="grand">Piano · two hands</option></select></label>
          <label class="field">Notation profile<select value={profileId} onchange={(e) => selectProfile(e.currentTarget.value)}>{#each profiles as id}<option value={id}>{id.replace(/-/g, ' ')}</option>{/each}</select></label>
          <button class="text-button" onclick={openSettings}>Customise colours & shapes <span aria-hidden="true">↗</span></button>
        {/if}
      </div>
      {#if opened}
      <div class="sidebar-section"><div class="eyebrow">MIDI TRACKS</div>
        {#each opened.tracks.filter(t => t.note_count > 0) as track}
          <label class="track"><input type="checkbox" checked={!options.tracks.length || options.tracks.includes(track.index)} onchange={() => toggleTrack(track.index)}/><span>{track.name}<small>{track.note_count} notes · track {track.index + 1}{track.programs.length ? ` · program ${track.programs.map(p => p + 1).join(', ')}` : ''}</small></span></label>
        {/each}
      </div>
      {/if}
      {#if settings}
      <div class="sidebar-section"><div class="eyebrow">02 · THE PRINTED PAGE</div>
        {#if opened}<label class="field">Score title<input maxlength="160" value={options.title || ''} placeholder="Use MIDI filename" oninput={(e) => { options = { ...options, title: e.currentTarget.value }; settings!.layout.show_title = true; }}/></label>{/if}
        <label class="field">Learning stage<select bind:value={settings.layout.preset}><option value="large">Large educational</option><option value="intermediate">Intermediate</option><option value="compact">Compact</option></select></label>
        <div class="field-row"><label class="field">Paper<select bind:value={settings.layout.paper}><option>A4</option><option>A3</option><option>Letter</option><option value="custom">Custom</option></select></label><label class="field">Orientation<select bind:value={settings.layout.orientation}><option value="landscape">Landscape</option><option value="portrait">Portrait</option></select></label></div>
      </div>
      {/if}
      {#if settings?.recent_files.length}
        <div class="sidebar-section recent"><div class="eyebrow">RECENT FILES</div>{#each settings.recent_files.slice(0, 5) as path}<button title={path} onclick={() => openMidi(path)} disabled={busy}>♫ <span>{fileName(path)}</span></button>{/each}</div>
      {/if}
      <div class="sidebar-footer"><div class="palette-key" aria-label="Note colour legend">{#each NOTES as note, i}<span><i style:background={settings?.notes.colors[note] || '#E94B4B'}></i>{settings?.notation.naming === 'letters' ? note : SOLFEGE[i]}</span>{/each}</div><p>Small steps.<br/><strong>Beautiful music.</strong></p><small>Open source · Made for learning</small></div>
    </aside>
    <main class="main-panel">
      <div class="score-toolbar"><div><span class="eyebrow">YOUR SHEET MUSIC</span><h1>{opened ? options.title || fileName(opened.path).replace(/\.midi?$/i, '').replace(/-/g, ' ') : 'A brighter way to read music.'}</h1>{#if opened}<p class="score-subtitle">{preview ? `${preview.measures} measures · ${preview.staves === 2 ? 'Piano · both hands' : 'Single staff'} · ${preview.pages.length} ${preview.pages.length === 1 ? 'page' : 'pages'}` : 'Preparing your sheet music…'}</p>{:else}<p class="score-subtitle">A familiar melody. A little colour. A new beginning.</p>{/if}</div><div class="toolbar-actions"><button class:active={inspector} class="quiet" onclick={() => inspector = !inspector} disabled={!preview}>Edit notes</button><button class="quiet" onclick={printScore} disabled={!canExport}>Print</button><button class="primary" onclick={() => exportScore('pdf')} disabled={!canExport}>↓ Export PDF</button></div></div>
      {#if error}<div class="message error" role="alert"><span>{error}</span><button aria-label="Dismiss error" onclick={() => error = ''}>×</button></div>{/if}
      {#if notice}<div class="message notice" role="status"><span>{notice}</span><button aria-label="Dismiss message" onclick={() => notice = ''}>×</button></div>{/if}
      <div class="preview-controls"><div class="zoom-controls"><button aria-label="Zoom out" onclick={() => changeZoom(-0.15)}>−</button><span>{fit === 'custom' ? Math.round(zoom * 100) + '%' : fit === 'page' ? 'Fit page' : 'Fit width'}</span><button aria-label="Zoom in" onclick={() => changeZoom(0.15)}>＋</button><span class="divider"></span><button class:active={fit === 'page'} onclick={() => fit = 'page'}>Fit page</button><button class:active={fit === 'width'} onclick={() => fit = 'width'}>Fit width</button></div><div class="page-controls"><button aria-label="Previous page" onclick={() => page--} disabled={page <= 0}>‹</button><span>{preview ? `${page + 1} / ${preview.pages.length}` : '— / —'}</span><button aria-label="Next page" onclick={() => page++} disabled={!preview || page >= preview.pages.length - 1}>›</button></div></div>
      <div class="score-area">
        <div class="preview-scroll" class:empty={!preview} bind:clientWidth={viewportWidth} bind:clientHeight={viewportHeight}>
          {#if preview}
            <div class="paper" class:fit-page={fit === 'page'} class:fit-width={fit === 'width'} style:width={`${Math.max(200, paperWidth)}px`} onclick={selectFromScore} onkeydown={selectFromScore} role="button" tabindex="0" aria-label="Sheet music; select a note to edit its duration, hand or voice">{@html preview.pages[page]}</div>
          {:else}
            <div class="welcome">
              <div class="welcome-score" aria-hidden="true"><div class="staff-lines"></div><span class="clef">𝄞</span>{#each [0,1,2,3,4,5,6] as i}<span class="welcome-note" style:left={`${20 + i * 10}%`} style:top={`${63 - [0,1,2,0,2,3,4][i] * 8}px`} style:color={settings?.notes.colors[NOTES[i]] || '#E94B4B'}><span class="note-stem"></span><ShapeIcon shape={shapes.find(s => s.id === (i > 3 ? 'square' : 'circle'))} size={26}/></span>{/each}</div>
              <span class="eyebrow">LET THE MUSIC BEGIN</span><h2>Every note has a colour.<br/>Every child has a rhythm.</h2><p>Bring a melody or a two-hand piano piece.<br/>Make a beautiful page to learn from, together.</p><button class="primary" onclick={() => openMidi()} disabled={busy || !settings}>＋ Open your first MIDI</button><small>Seven colours · Nine octave shapes · Entirely on your computer</small>
            </div>
          {/if}
          {#if busy || pending}<div class="render-status" role="status"><span class="spinner"></span>{busy ? 'Reading your MIDI…' : 'Engraving your music…'}<small>Layout, voices & vector pages</small></div>{/if}
        </div>
        {#if inspector && preview && settings}
          <aside class="inspector"><div class="inspector-heading"><h2>Note inspector</h2><button aria-label="Close note inspector" onclick={() => inspector = false}>×</button></div><p class="small muted">Select a note on the page or below. Corrections are saved for this MIDI file.</p>
            {#if activeNote}
              <div class="selected-note"><strong>{displayNote(activeNote.midi, settings.notation.naming, preview?.spellings?.[String(activeNote.id)])}</strong><small>Note #{activeNote.id} · track {activeNote.track + 1}</small></div>
              <label class="field">Duration<select value={options.durations?.[String(activeNote.id)]?.value || ''} onchange={(e) => setDuration(activeNote!.id, e.currentTarget.value as NoteValue | '')}><option value="">Automatic · from MIDI</option>{#each NOTE_VALUES as duration}<option value={duration.value}>{duration.label}</option>{/each}</select></label>
              <label class="field">Dots<select value={options.durations?.[String(activeNote.id)]?.dots || 0} disabled={!options.durations?.[String(activeNote.id)]} onchange={(e) => setDots(activeNote!.id, Number(e.currentTarget.value))}><option value={0}>No dot</option><option value={1}>One dot · ×1.5</option><option value={2}>Two dots · ×1.75</option></select></label>
              <p class="small muted">Applies to the complete note, including tied pieces. Its start and pitch stay unchanged; following notes do not move.</p>
              <button class="text-button" disabled={!options.durations?.[String(activeNote.id)]} onclick={() => setDuration(activeNote!.id, '')}>Restore automatic duration</button>
              <label class="field">Hand / staff<select value={options.assignments[String(activeNote.id)]?.hand || activeNote.hand || ''} disabled={preview.staves < 2} onchange={(e) => assign(activeNote!.id, e.currentTarget.value as Hand, options.assignments[String(activeNote!.id)]?.voice || null)}><option value="">Single staff</option><option value="right">Right · treble</option><option value="left">Left · bass</option></select></label>
              <label class="field">Voice<select value={options.assignments[String(activeNote.id)]?.voice || ''} onchange={(e) => assign(activeNote!.id, options.assignments[String(activeNote!.id)]?.hand || null, e.currentTarget.value ? Number(e.currentTarget.value) : null)}><option value="">Automatic (currently {activeNote.voice})</option>{#each Array.from({ length: 32 }, (_, i) => i + 1) as v}<option value={v}>Voice {v}</option>{/each}</select></label>
              <div class="timing-table"><span></span><span>Original</span><span>Score</span><span>Start</span><span>{(activeNote.original_start / 960).toFixed(3)}</span><span>{(activeNote.start / 960).toFixed(3)}</span><span>Length</span><span>{((activeNote.original_end - activeNote.original_start) / 960).toFixed(3)}</span><span>{((activeNote.end - activeNote.start) / 960).toFixed(3)}</span></div><p class="small muted">Times in quarter-note beats from the start.</p><button class="text-button" onclick={() => resetAssignment(activeNote!.id)}>Restore automatic hand / voice</button>
            {/if}
            <label class="field note-search">Find note<input placeholder="Name or note number" bind:value={noteFilter} oninput={() => notePage = 0}/></label>
            <div class="note-list">{#each noteRows as n}<button class:selected={selectedNote === n.id} onclick={() => selectedNote = n.id}><span>{displayNote(n.midi, settings.notation.naming, preview?.spellings?.[String(n.id)])}</span><small>#{n.id} · {n.hand === 'left' ? 'L' : n.hand === 'right' ? 'R' : '—'} · voice {n.voice}</small></button>{/each}</div><div class="page-controls"><button disabled={notePage === 0} onclick={() => notePage--}>‹</button><span>{notePage + 1} / {Math.max(1, Math.ceil(filteredNotes.length / 60))}</span><button disabled={(notePage + 1) * 60 >= filteredNotes.length} onclick={() => notePage++}>›</button></div>
          </aside>
        {/if}
      </div>
      {#if currentWarnings.length || preview?.engraving_warnings.length}
        <div class="warnings"><button class="warnings-toggle" onclick={() => warningsOpen = !warningsOpen}>ⓘ {currentWarnings.length + (preview?.engraving_warnings.length || 0)} {(currentWarnings.length + (preview?.engraving_warnings.length || 0)) === 1 ? 'thing' : 'things'} to review <span>{warningsOpen ? '−' : '+'}</span></button>{#if warningsOpen}<div class="warnings-content">{#each currentWarnings as warning}<p>{warning.message}{#if warning.notes.length} <button class="text-button" onclick={() => { selectedNote = warning.notes[0]; inspector = true; }}>Review notes</button>{/if}</p>{/each}{#each preview?.engraving_warnings || [] as warning}<p>{warning}</p>{/each}</div>{/if}</div>
      {/if}
      <footer class="score-footer"><span><span class="status-dot"></span>{pending || busy ? 'Working locally' : preview ? 'Ready to print · vector quality' : 'Your music stays on this device'}</span><div><button onclick={() => exportScore('svg')} disabled={!canExport}>Export SVG</button><span>·</span><button onclick={() => exportScore('musicxml')} disabled={!canExport}>Export MusicXML</button></div></footer>
    </main>
  </div>
</div>

{#if settingsOpen && settings && defaults}
  <div class="settings-overlay" role="presentation">
    <dialog open class="settings-window" aria-modal="true" aria-labelledby="settings-title" tabindex="-1">
      <header><div><span class="eyebrow">MAKE IT YOURS</span><h2 id="settings-title">A notation for every learner.</h2></div><button aria-label="Close settings" onclick={cancelSettings}>×</button></header>
      <div class="settings-body"><nav aria-label="Settings tabs">{#each ['Notes & colours','Octave shapes','Musical notation','Page layout','Profiles'] as name}<button class:selected={tab === name} onclick={() => tab = name}>{name}</button>{/each}<div class="settings-tip"><span>●</span><p>Changes appear on your score as you make them.</p></div></nav>
        <div class="settings-content">
          {#if tab === 'Notes & colours'}
            <h3>Every pitch has its colour.</h3><p class="muted">A note keeps the same colour in every octave, on either hand.</p>
            <label class="field inline-field">Note names<select bind:value={settings.notation.naming}><option value="solfege">Do, Ré, Mi · fixed-do solfège</option><option value="letters">C, D, E · letter names</option></select></label>
            <div class="colour-grid">{#each NOTES as n, i}<div class="colour-entry"><div class="colour-preview" style:color={settings.notes.colors[n]}><ShapeIcon shape={shapes.find(s => s.id === settings!.octaves.shapes['4'])} size={42}/></div><strong>{settings.notation.naming === 'solfege' ? SOLFEGE[i] : n}<small>{settings.notation.naming === 'solfege' ? n : SOLFEGE[i]}</small></strong><input type="color" aria-label={`${SOLFEGE[i]} colour picker`} value={settings.notes.colors[n]} oninput={(e) => settings!.notes.colors[n] = e.currentTarget.value.toUpperCase()}/><input class="hex-input" aria-label={`${SOLFEGE[i]} hexadecimal colour`} maxlength="7" bind:value={settings.notes.colors[n]}/><button class="quiet small" onclick={() => settings!.notes.colors[n] = defaults!.notes.colors[n]} aria-label={`Reset ${SOLFEGE[i]} colour`}>↺</button></div>{/each}</div>
            <button class="text-button" onclick={() => settings!.notes = structuredClone(defaults!.notes)}>Restore original palette</button><p class="small muted">Sharps and flats inherit the letter's colour. Optional accidental colours can be imported in a TOML profile.</p>
          {:else if tab === 'Octave shapes'}
            <h3>Nine octaves. Nine distinct shapes.</h3><p class="muted">Middle C is C4. Select an octave, then choose its notehead.</p>
            <div class="octave-strip">{#each Array.from({ length: 9 }, (_, i) => String(i)) as octave}<button class:selected={selectedOctave === octave} onclick={() => selectedOctave = octave}><ShapeIcon shape={shapes.find(s => s.id === settings!.octaves.shapes[octave])} size={30}/><span>{octave}</span></button>{/each}</div>
            <h4>Shape for octave {selectedOctave}</h4><div class="shape-gallery">{#each shapes as shape}<button class:selected={settings.octaves.shapes[selectedOctave] === shape.id} onclick={() => settings!.octaves.shapes[selectedOctave] = shape.id}><span><ShapeIcon {shape} size={40}/><ShapeIcon {shape} size={40} hollow outlineWidth={settings.layout.hollow_outline_width}/></span><small>{shape.id.replace(/_/g, ' ')}</small></button>{/each}</div>
            <label class="field inline-field">Unmapped octaves<select bind:value={settings.octaves.fallback}>{#each shapes as shape}<option value={shape.id}>{shape.id.replace(/_/g, ' ')}</option>{/each}</select></label>
            <button class="text-button" onclick={() => settings!.octaves = structuredClone(defaults!.octaves)}>Restore all nine original shapes</button>
          {:else if tab === 'Musical notation'}
            <h3>Keep the rhythm. Find the right balance.</h3><p class="muted">MIDI records a performance. These settings help interpret it as notation.</p>
            <label class="check-field"><input type="checkbox" bind:checked={settings.notation.show_note_labels}/>Print note names below noteheads</label>
            <label class="check-field"><input type="checkbox" bind:checked={settings.notation.show_tempo}/>Print tempo markings</label>
            <div class="settings-grid"><label class="field">Single staff clef<select bind:value={settings.notation.single_clef}><option value="treble">Treble</option><option value="bass">Bass</option></select></label><label class="field">Accidentals<select bind:value={settings.notation.accidentals}><option value="standard">Standard</option><option value="cautionary">Include cautionary reminders</option></select></label>
            <label class="field">Stems for single-voice staves<select bind:value={settings.notation.stem_direction}><option value="auto">Automatic</option><option value="up">Upward</option><option value="down">Downward</option></select></label>
            <label class="field">Key signature<select bind:value={settings.notation.key_override}><option value={null}>Use MIDI / inferred C major</option>{#each [-7,-6,-5,-4,-3,-2,-1,0,1,2,3,4,5,6,7] as fifths}<option value={fifths}>{fifths === 0 ? 'C major' : `${Math.abs(fifths)} ${fifths < 0 ? 'flats' : 'sharps'} · major`}</option>{/each}</select></label>
            <label class="field">Rhythm resolution<select bind:value={settings.transcription.quantization}><option value="auto">Automatic · includes triplets</option><option value="quarter">Quarter notes</option><option value="eighth">Eighth notes</option><option value="sixteenth">Sixteenth notes</option><option value="thirty_second">32nd notes</option><option value="triplet">Eighth-note triplets</option></select></label>
            <label class="field">Quantization strength · {Math.round(settings.transcription.strength * 100)}%<input type="range" min="0" max="1" step="0.05" bind:value={settings.transcription.strength}/></label><label class="field">Hand assignment<select bind:value={settings.transcription.hand_assignment}><option value="auto">Automatic · tracks and continuity</option><option value="tracks">Use separate MIDI tracks</option><option value="heuristic">Use pitch groups and timing</option></select></label>
            <label class="field">Left-hand track<select bind:value={settings.transcription.left_track}><option value={null}>Automatic</option>{#each opened?.tracks.filter(t => t.note_count > 0) || [] as t}<option value={t.index}>{t.name}</option>{/each}</select></label><label class="field">Right-hand track<select bind:value={settings.transcription.right_track}><option value={null}>Automatic</option>{#each opened?.tracks.filter(t => t.note_count > 0) || [] as t}<option value={t.index}>{t.name}</option>{/each}</select></label>
            <label class="field">Initial hand division · MIDI pitch<input type="number" min="0" max="127" bind:value={settings.transcription.split_midi_note}/></label></div>
            <label class="check-field"><input type="checkbox" bind:checked={settings.transcription.use_sustain}/>Use pedal-sustained lengths in notation</label><p class="small muted">Pedal resonance is retained on import. Printed notation normally follows key release. Review inferred hands and voices in the note inspector.</p>
          {:else if tab === 'Page layout'}
            <h3>A page that gives music room.</h3><p class="muted">The music reflows to your page. PDF and preview share the same engraving.</p>
            <div class="preset-cards">{#each [['large','Large','A little more room to learn.'],['intermediate','Intermediate','A comfortable everyday balance.'],['compact','Compact','Conventional sheet music.']] as preset}<button class:selected={settings.layout.preset === preset[0]} onclick={() => settings!.layout.preset = preset[0] as Settings['layout']['preset']}><strong>{preset[1]}</strong><small>{preset[2]}</small></button>{/each}</div>
            <div class="settings-grid"><label class="field">Paper size<select bind:value={settings.layout.paper}><option>A4</option><option>A3</option><option>Letter</option><option value="custom">Custom</option></select></label><label class="field">Orientation<select bind:value={settings.layout.orientation}><option value="landscape">Landscape</option><option value="portrait">Portrait</option></select></label>
            {#if settings.layout.paper === 'custom'}<label class="field">Width (mm)<input type="number" min="80" max="2000" bind:value={settings.layout.width_mm}/></label><label class="field">Height (mm)<input type="number" min="80" max="2000" bind:value={settings.layout.height_mm}/></label>{/if}
            <label class="field">Margins (mm)<input type="number" min="0" max="100" step="0.5" bind:value={settings.layout.margin_mm}/></label><label class="field">Staff spacing (staff spaces)<input type="number" min="6" max="40" bind:value={settings.layout.staff_spacing}/></label><label class="field">Notehead scale<input type="number" min="0.7" max="1.6" step="0.05" bind:value={settings.layout.note_scale}/></label><label class="field">Systems per page<select bind:value={settings.layout.systems_per_page}><option value={null}>Automatic</option>{#each [1,2,3,4,5,6,7,8,9,10,11,12] as n}<option value={n}>{n}</option>{/each}</select></label></div><label class="check-field"><input type="checkbox" bind:checked={settings.layout.page_numbers}/>Print page numbers</label>
            <div class="settings-grid"><label class="field">Staff size (points; blank = automatic)<input type="number" min="16" max="72" step="1" bind:value={settings.layout.staff_size_pt}/></label><label class="field">Bars per line<select bind:value={settings.layout.measures_per_system}><option value={null}>Automatic</option>{#each Array.from({length:16}, (_, i) => i+1) as n}<option value={n}>{n}</option>{/each}</select></label></div>
            <label class="field inline-field">Hollow notehead outline (staff spaces)<input type="number" min="0.08" max="0.30" step="0.02" bind:value={settings.layout.hollow_outline_width}/></label>
            <label class="check-field"><input type="checkbox" bind:checked={settings.layout.show_title}/>Print score title</label><label class="check-field"><input type="checkbox" bind:checked={settings.layout.show_bar_numbers}/>Print bar numbers</label>
          {:else}
            <h3>Your own way to read music.</h3><p class="muted">Keep separate profiles for learners, print sizes or classroom activities.</p>
            <label class="field">Current profile<input bind:value={settings.profile} maxlength="120"/></label>
            <div class="profile-actions"><button class="secondary" onclick={saveCurrentProfile}>Save current profile</button><button class="secondary" onclick={importProfile}>Import TOML</button><button class="secondary" onclick={exportProfile}>Export TOML</button><button class="secondary" onclick={() => { resetSettings(); profileId = 'original-piano'; }}>Reset to Original Piano</button></div>
            <hr/><h4>Save a profile</h4><div class="settings-grid"><label class="field">Action<select bind:value={profileAction}><option value="create">Create from factory defaults</option><option value="duplicate">Duplicate current settings</option><option value="rename">Rename current profile</option></select></label><label class="field">Profile name<input bind:value={profileName} placeholder="e.g. Emma's piano" maxlength="80"/></label></div><button class="primary" onclick={saveProfile}>Save profile</button><p class="small muted">Built-in factory profiles stay available. Renaming a factory profile creates a personal copy.</p>
          {/if}
          {#if error}<div class="message error" role="alert">{error}</div>{/if}
        </div>
      </div>
      <footer><button class="text-button" onclick={resetSettings}>Restore defaults</button><div><button class="secondary" onclick={cancelSettings}>Cancel</button><button class="primary" onclick={saveSettings}>Save settings</button></div></footer>
    </dialog>
  </div>
{/if}
