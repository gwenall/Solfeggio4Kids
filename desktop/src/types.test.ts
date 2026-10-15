import { describe, it, expect } from 'vitest';
import { displayNote, profileFilename, fileName } from './types';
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
