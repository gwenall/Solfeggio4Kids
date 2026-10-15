export type NoteName = 'C' | 'D' | 'E' | 'F' | 'G' | 'A' | 'B';
export type Hand = 'left' | 'right';
export interface Shape { id: string; path: string; stem_y: number }
export interface Settings {
  schema_version: number; profile: string;
  notation: { naming: 'solfege' | 'letters'; show_note_labels: boolean; show_tempo: boolean; stem_direction: 'auto' | 'up' | 'down'; score_mode: 'auto' | 'single' | 'grand'; single_clef: 'treble' | 'bass'; accidentals: 'standard' | 'cautionary'; key_override?: number | null };
  notes: { colors: Record<NoteName, string>; accidentals: Record<string, string> };
  octaves: { shapes: Record<string, string>; fallback: string };
  layout: { paper: 'A4' | 'A3' | 'Letter' | 'custom'; orientation: 'portrait' | 'landscape'; preset: 'large' | 'intermediate' | 'compact'; margin_mm: number; width_mm: number; height_mm: number; staff_spacing: number; note_scale: number; hollow_outline_width: number; staff_size_pt?: number | null; measures_per_system?: number | null; systems_per_page?: number | null; page_numbers: boolean; show_title: boolean; show_bar_numbers: boolean };
  transcription: { quantization: 'auto' | 'quarter' | 'eighth' | 'sixteenth' | 'thirty_second' | 'triplet'; strength: number; hand_assignment: 'auto' | 'tracks' | 'heuristic'; split_midi_note: number; left_track?: number | null; right_track?: number | null; use_sustain: boolean };
  export: { format: string; vector_output: boolean };
  custom_shapes: Shape[]; recent_files: string[];
}
export interface ConversionWarning { code: string; message: string; notes: number[] }
export interface Track { index: number; name: string; programs: number[]; note_count: number }
export type NoteValue = 'whole' | 'half' | 'quarter' | 'eighth' | 'sixteenth';
export interface NoteDuration { value: NoteValue; dots: number }
export interface Options { title?: string | null; tracks: number[]; assignments: Record<string, { hand: Hand | null; voice: number | null }>; durations?: Record<string, NoteDuration> }
export const NOTE_VALUES: { value: NoteValue; label: string }[] = [
  { value: 'whole', label: 'Whole note · ronde (4 beats)' },
  { value: 'half', label: 'Half note · blanche (2 beats)' },
  { value: 'quarter', label: 'Quarter note · noire (1 beat)' },
  { value: 'eighth', label: 'Eighth note · croche (½ beat)' },
  { value: 'sixteenth', label: 'Sixteenth note · double croche (¼ beat)' },
];
/** Keep duration and staff/voice corrections independent, including legacy files. */
export function withNoteDuration(options: Options, id: number, duration: NoteDuration | null): Options {
  const durations = { ...options.durations };
  if (duration) durations[String(id)] = duration;
  else delete durations[String(id)];
  return { ...options, durations };
}
export interface Opened { path: string; tracks: Track[]; warnings: ConversionWarning[]; options: Options }
export interface Timing { id: number; midi: number; track: number; original_start: number; original_end: number; start: number; end: number; hand: Hand | null; voice: number; origin: string }
export interface SpelledPitch { class: NoteName; accidental: number; octave: number }
export interface Preview { spellings?: Record<string, SpelledPitch>; key: number; pages: string[]; timing: Timing[]; warnings: ConversionWarning[]; staves: number; measures: number; engraving_warnings: string[] }
export const NOTES: NoteName[] = ['C', 'D', 'E', 'F', 'G', 'A', 'B'];
export const SOLFEGE = ['Do', 'Ré', 'Mi', 'Fa', 'Sol', 'La', 'Si'];
export function displayNote(midi: number, naming: string, spelling?: SpelledPitch): string {
  if (spelling) {
    const name = naming === 'solfege' ? SOLFEGE[NOTES.indexOf(spelling.class)] : spelling.class;
    const accidental = ({ '-2': '𝄫', '-1': '♭', '0': '', '1': '♯', '2': '𝄪' } as Record<string, string>)[String(spelling.accidental)] || '';
    return name + accidental + spelling.octave;
  }
  const classes = ['C', 'C♯', 'D', 'D♯', 'E', 'F', 'F♯', 'G', 'G♯', 'A', 'A♯', 'B'];
  const letter = classes[midi % 12];
  const base = letter[0] as NoteName;
  return (naming === 'solfege' ? SOLFEGE[NOTES.indexOf(base)] + letter.slice(1) : letter) + (Math.floor(midi / 12) - 1);
}
export function profileFilename(name: string): string {
  return name.normalize('NFD').replace(/[\u0300-\u036f]/g, '').toLowerCase().replace(/[^a-z0-9_-]+/g, '-').replace(/^-|-$/g, '').slice(0, 80);
}
export function fileName(path: string): string { return path.split(/[\\/]/).pop() || path; }
