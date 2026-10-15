import { describe, it, expect } from 'vitest';
import { displayNote, profileFilename, fileName, withNoteDuration, type Options } from './types';
describe('display and filesystem names', () => {
  it('uses scientific pitch labels and fixed-do aliases', () => {
    expect(displayNote(60, 'solfege')).toBe('Do4'); expect(displayNote(61, 'letters')).toBe('C♯4');
    expect(displayNote(21, 'letters')).toBe('A0'); expect(displayNote(108, 'letters')).toBe('C8');
  });
  it('keeps the actual score spelling in flat keys and across naming modes', () => {
    const bFlat = { class: 'B' as const, accidental: -1, octave: 4 };
    expect(displayNote(70, 'letters', bFlat)).toBe('B♭4');
    expect(displayNote(70, 'solfege', bFlat)).toBe('Si♭4');
    expect(displayNote(65, 'letters', { class: 'E', accidental: 1, octave: 4 })).toBe('E♯4');
    expect(displayNote(60, 'letters', { class: 'B', accidental: 1, octave: 3 })).toBe('B♯3');
  });
  it('normalizes user profile names into safe filenames', () => {
    expect(profileFilename('Ré & Emma')).toBe('re-emma'); expect(profileFilename('../../')).toBe('');
    expect(fileName('/home/learner/my song.mid')).toBe('my song.mid');
  });
});
describe('independent note corrections', () => {
  it('adds and resets duration without changing legacy staff and voice assignments', () => {
    const original: Options = { tracks: [1], assignments: { '12': { hand: 'left', voice: 2 } } };
    const corrected = withNoteDuration(original, 12, { value: 'half', dots: 0 });
    expect(corrected.durations?.['12']).toEqual({ value: 'half', dots: 0 });
    expect(original.durations).toBeUndefined();
    expect(corrected.assignments).toEqual(original.assignments);
    const restored = withNoteDuration(corrected, 12, null);
    expect(restored.durations).toEqual({});
    expect(restored.assignments['12']).toEqual({ hand: 'left', voice: 2 });
    expect(corrected.durations?.['12']).toEqual({ value: 'half', dots: 0 });
  });
  it('changes one source note while preserving other duration corrections', () => {
    const original: Options = { tracks: [], assignments: {}, durations: { '1': { value: 'whole', dots: 1 } } };
    const corrected = withNoteDuration(original, 2, { value: 'half', dots: 0 });
    expect(corrected.durations?.['1']).toEqual({ value: 'whole', dots: 1 });
    expect(withNoteDuration(corrected, 2, null).durations).toEqual(original.durations);
  });
});
