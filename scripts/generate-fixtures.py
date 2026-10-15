#!/usr/bin/env python3
"""Rebuild deterministic, freely reusable SMF test inputs with no Python dependencies."""
from pathlib import Path
import struct

ROOT = Path(__file__).resolve().parents[1] / 'tests/fixtures'
PPQ = 480

def variable(n):
    result = [n & 127]
    while n > 127:
        n >>= 7
        result.insert(0, 128 | (n & 127))
    return bytes(result)

def meta(kind, data):
    return bytes([255, kind]) + variable(len(data)) + data

def track(events):
    events = sorted(enumerate(events), key=lambda e: (e[1][0], e[0]))
    data = b''
    cursor = 0
    for _, (at, payload) in events:
        data += variable(at - cursor) + payload
        cursor = at
    data += b'\0\xff\x2f\0'
    return b'MTrk' + struct.pack('>I', len(data)) + data

def notes(name, values, channel=0):
    events = [(0, meta(3, name.encode())), (0, bytes([192 + channel, 0]))]
    for pitch, start, duration in values:
        events += [(start, bytes([144 + channel, pitch, 96])),
                   (start + duration, bytes([128 + channel, pitch, 0]))]
    return events

def write(name, tracks, extra=(), signatures=True, tempo_bpm=120, fifths=0):
    conductor = [(0, meta(81, (60_000_000 // tempo_bpm).to_bytes(3, 'big')))]
    if signatures:
        conductor += [(0, meta(88, bytes([4, 2, 24, 8]))),
                      (0, meta(89, struct.pack('bB', fifths, 0)))]
    data = [conductor + list(extra)] + tracks
    ROOT.joinpath(name + '.mid').write_bytes(b'MThd' + struct.pack('>IHHH', 6, 1, len(data), PPQ) + b''.join(track(t) for t in data))

# Simplified public-domain nursery variant, distinct from the supplied photograph.
melody = [(60,1),(60,1),(67,1),(67,1),(69,1),(69,1),(67,2),
          (65,1),(65,1),(64,1),(64,1),(62,1),(62,1),(60,2),
          (67,1),(67,1),(65,1),(65,1),(64,1),(64,1),(62,2),
          (67,1),(67,1),(65,1),(65,1),(64,1),(64,1),(62,2),
          (60,1),(60,1),(67,1),(67,1),(69,1),(69,1),(67,2),
          (65,1),(65,1),(64,1),(64,1),(62,1),(62,1),(60,2)]
at = 0
values = []
for pitch, beats in melody:
    values.append((pitch, at, beats * PPQ))
    at += beats * PPQ
write('baa-baa-black-sheep', [notes('Melody', values)])

# Manual transcription of the supplied handwritten 21052.jpg, as written.
# In particular, bars 6 and 8 end on D4; do not substitute a familiar C4 ending.
# No tempo is visible in the photograph: write() supplies an assumed 120 BPM.
reference_bars = [
    [(60,1),(60,1),(67,1),(67,1)],
    [(69,.5),(71,.5),(72,.5),(69,.5),(67,2)],
    [(65,1),(65,1),(64,1),(64,1)],
    [(62,1),(62,1),(60,2)],
    [(67,1),(67,.5),(67,.5),(65,1),(65,1)],
    [(64,1),(64,.5),(64,.5),(62,2)],
    [(67,1),(67,.5),(67,.5),(65,.5),(65,.5),(65,.5),(65,.5)],
    [(64,1),(64,.5),(64,.5),(62,2)],
]
at = 0
reference = []
for bar in reference_bars:
    assert sum(duration for _, duration in bar) == 4
    for pitch, beats in bar:
        duration = int(beats * PPQ)
        reference.append((pitch, at, duration))
        at += duration
write('baa-baa-black-sheep-reference', [notes('Reference melody', reference)])

# Source-assisted reconstruction of the user's approximate 21069.jpg sketch.
# Melody checked against Richard Shann's Denemo UneJeuneFillette score:
# https://www.denemo.org/~rshann/DenemoScores/anon/UneJeuneFillette.denemo.gz
# Only the traditional melody is used, without the modern continuo arrangement.
# Transpose its stored melody down four semitones and double rhythmic values
# to keep the photographed C4-C5 register and quarter-note opening in 4/4.
# This is NOT a literal reading of every handwritten note; see the comparison.
fillette_opening = [
    (65,1),(67,1),(68,1),(65,1),(67,2),(60,1),(60,1),
    (65,2),(67,2),
]
fillette_a_open = fillette_opening + [(60,3),(60,1)]
fillette_a_close = fillette_opening + [(60,4)]
fillette_b = [
    (72,2),(72,1),(70,1),(68,3),(67,1),
    (68,1),(70,1),(72,1),(72,1),(70,2),(67,1),(67,1),
    (68,2),(65,1),(65,1),(67,1.5),(65,.5),(63,.5),(62,.5),(60,1),
    (62,1),(65,1),(65,1),(64,1),(65,3),
]
assert sum(d for _, d in fillette_a_open) == 16
assert sum(d for _, d in fillette_a_close) == 16
assert sum(d for _, d in fillette_b) == 31
for name, phrases in [
    ('une-jeune-fillette', [(60,1)] + fillette_a_close + fillette_b),
    ('une-jeune-fillette-reprises',
     [(60,1)] + fillette_a_open + fillette_a_close
     + fillette_b + [(None,1)] + fillette_b + [(None,1)]),
]:
    # Explicit three-beat lead-in locates the pickup on beat four. The current
    # score model has no partial-bar/repeat nodes: use rests and unfold repeats.
    at = 3 * PPQ
    values = []
    for pitch, beats in phrases:
        duration = int(beats * PPQ)
        if pitch is not None:
            values.append((pitch, at, duration))
        at += duration
    melody_track = notes('Une jeune fillette - melodie reconstituee', values)
    melody_track.append((0, meta(1, (
        'Source-assisted reconstruction of approximate 21069.jpg, not a literal '
        'transcription. Uncertain pitches/rhythms regularized using the Denemo '
        'melody; assumed quarter=100. See docs/une-jeune-fillette.md.'
    ).encode())))
    melody_track.append((at, meta(6, b'Fin')))
    # SMF can describe the three-flat signature but cannot name F Dorian.
    # Its relative-major flag records the signature, not a claimed tonal centre.
    write(name, [melody_track], tempo_bpm=100, fifths=-3)

# Complete upper voice as stored in the Denemo source, without adapting it to
# the photograph: original pitches, durations, zero-flat signature and 110 BPM.
# Source: https://www.denemo.org/~rshann/DenemoScores/anon/UneJeuneFillette.denemo.gz
# Its optional print-only transposition is not applied to these stored pitches.
# Play written notes once; the source's repeat barlines are not MIDI notes.
fillette_source_bars = [
    [(64,.5)],
    [(69,.5),(71,.5),(72,.5),(69,.5),(71,1),(64,.5),(64,.5)],
    [(69,1),(71,1),(64,1.5),(64,.5)],
    [(69,.5),(71,.5),(72,.5),(69,.5),(71,1),(64,.5),(64,.5)],
    [(69,1),(71,1),(64,2)],
    [(76,1),(76,.5),(74,.5),(72,1.5),(71,.5)],
    [(72,.5),(74,.5),(76,.5),(76,.5),(74,1),(71,.5),(71,.5)],
    [(72,1),(69,.5),(69,.5),(71,.75),(69,.25),(67,.25),(66,.25),(64,.5)],
    [(66,.5),(69,.5),(69,.5),(68,.5),(69,1.5)],
]
assert [sum(d for _, d in bar) for bar in fillette_source_bars] == [.5] + [4]*7 + [3.5]
at = int(3.5 * PPQ)  # Explicit rest before the source's eighth-note pickup.
values = []
for bar in fillette_source_bars:
    for pitch, beats in bar:
        duration = int(beats * PPQ)
        values.append((pitch, at, duration))
        at += duration
assert len(values) == 47
source_voice = notes('Une jeune fillette - main droite (voix superieure)', values)
source_voice.append((0, meta(1, (
    'Complete upper voice of Denemo UneJeuneFillette, stored pitches and '
    'original durations, quarter=110. Written notes once; no accompaniment. '
    'See docs/une-jeune-fillette-main-droite.md.'
).encode())))
write('une-jeune-fillette-main-droite', [source_voice], tempo_bpm=110)

# Whole/half/short notes and mixed oval/square chords for large-print glyph review.
write('notehead-readability', [notes('Readability study', [
    (60,0,1920),
    (62,1920,960),(64,2880,960),
    (65,3840,480),(67,4320,480),(69,4800,240),(71,5040,240),(72,5280,480),
    (60,5760,960),(64,5760,960),(67,5760,960),(71,6720,960),(72,6720,960),
])])

right, left = [], []
for bar in range(8):
    at = bar * 1920
    root = [60,65,67,60][bar % 4]
    right.append((root + 12, at, 1920))  # Independent held upper voice.
    for beat, interval in enumerate([0,4,7,4]):
        right += [(root+interval, at+beat*480, 480), (root+interval+3, at+beat*480, 480)]
    left += [(root-24, at, 960), (root-12, at, 960), (root-17, at+960, 960), (root-5, at+960, 960)]
# High notes explicitly played by the left hand, below the right hand's sustained voice.
left += [(76, 15360, 480), (79, 15840, 480)]
right += [(60,15360,960)]
write('two-hand-piano', [notes('Right hand', right, 0), notes('Left hand', left, 1)])
write('polyphonic', [notes('Melody', [(72,0,3840),(60,0,480),(64,480,480),(67,960,960),(62,1920,1440)])])
write('cross-hands', [notes('Right hand',[(48,0,960),(60,960,960)]),notes('Left hand',[(76,0,960),(79,960,960)],1)])
write('dotted-tuplets', [notes('Melody',[(60,0,720),(62,720,240),(64,960,160),(65,1120,160),(67,1280,160),(69,1440,480)])])
write('ties-rests', [notes('Melody',[(60,240,2400),(64,3360,1440),(67,5280,480)])])
write('signature-tempo-changes', [notes('Melody',[(60,i*480,480) for i in range(14)])],
      [(1920,meta(88,bytes([3,2,24,8]))),(3360,meta(88,bytes([6,3,24,8]))),
       (2880,meta(81,bytes([9,39,192]))),(4800,meta(89,bytes([255,0])))])
write('ambiguous-key', [notes('Melody',[(61,0,480),(66,480,480),(70,960,960)])],signatures=False)
# Merged input specifically exercises pitch/timing staff heuristics.
write('merged-hands', [notes('Piano',right+left)])
write('nine-octaves', [notes('Right hand',[(21 if octave==0 else 12*(octave+1),octave*1920,dur) for octave in range(9) for dur in [480]]),
                       notes('Left hand',[(21 if octave==0 else 12*(octave+1),octave*1920+960,960) for octave in range(9)],1)])
# Seconds across B4/C5 test adjacent circle/square collision handling. Both staves
# contain independent overlapping voices, including a tied bass note.
dense = [60, 62, 64, 65, 67, 69, 71, 72]
rh = [(pitch, start, duration) for start, duration in [(0,960),(960,480),(1440,240),(1680,240),(1920,1920)] for pitch in dense]
lh = [(36,0,3840)] + [(pitch,start,480) for start in range(0,3840,480) for pitch in [48,50,53,55,57,60]]
write('dense-mixed-chords', [notes('Right hand',rh), notes('Left hand',lh,1)])
ROOT.joinpath('malformed.mid').write_bytes(b'MThd\0\0\0\x06\0\x01\0\x01\x01\xe0MTrk\0\0\x10\0\0\x90\x3c')
print('Generated', len(list(ROOT.glob('*.mid'))), 'MIDI fixtures')
