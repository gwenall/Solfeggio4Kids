from pathlib import Path
import json, os
os.chdir(Path(__file__).resolve().parents[1])
shapes=[
# Octave 0 is the slanted hexagon of the reference keyboard stickers (A0, B0).
('hexagon','M 0.39 0.68 L 0.46 0.2 L 0.06 -0.5 L -0.39 -0.68 L -0.46 -0.2 L -0.06 0.5 Z',0),
('semicircle_down','M -0.65 0.4 L 0.65 0.4 C 0.65 -0.8 -0.65 -0.8 -0.65 0.4 Z',0.65),
('double_triangle_down','M -0.6 0.55 L 0.6 0.55 L 0.32 0.2 L 0.6 0.2 L 0 -0.55 L -0.6 0.2 L -0.32 0.2 Z',0.8),
('triangle_down','M -0.65 0.45 L 0.65 0.45 L 0 -0.55 Z',0.8),
('circle','M -0.55 0 C -0.55 0.733 0.55 0.733 0.55 0 C 0.55 -0.733 -0.55 -0.733 -0.55 0 Z',0),
('square','M -0.52 -0.5 L 0.52 -0.5 L 0.52 0.5 L -0.52 0.5 Z',0),
('triangle_up','M -0.65 -0.45 L 0.65 -0.45 L 0 0.55 Z',-0.8),
('double_triangle_up','M -0.6 -0.55 L 0.6 -0.55 L 0.32 -0.2 L 0.6 -0.2 L 0 0.55 L -0.6 -0.2 L -0.32 -0.2 Z',-0.8),
('semicircle_up','M -0.65 -0.4 L 0.65 -0.4 C 0.65 0.8 -0.65 0.8 -0.65 -0.4 Z',-0.65),
# Former octave-0 shape, kept so saved profiles that name it stay valid.
('oval','M -0.85 0 C -0.85 0.55 0.85 0.55 0.85 0 C 0.85 -0.55 -0.85 -0.55 -0.85 0 Z',0)]
# Cubic circle uses four quarter arcs; extrema, rather than control points, set its radius.
shapes[4]=('circle','M 0.55 0 C 0.55 0.304 0.304 0.55 0 0.55 C -0.304 0.55 -0.55 0.304 -0.55 0 C -0.55 -0.304 -0.304 -0.55 0 -0.55 C 0.304 -0.55 0.55 -0.304 0.55 0 Z',0)
Path('resources/shapes/registry.json').write_text(json.dumps([dict(id=i,path=p,stem_y=y) for i,p,y in shapes],indent=2)+'\n')
scm='''% Shared vector paths, in staff-space units (positive y points up).
#(define cs-shapes '(
'''+''.join(f' ({i} ({p}) {y})\n' for i,p,y in shapes)+'''))
#(define (cs-notehead shape)
   (lambda (grob)
     (let* ((entry (assq shape cs-shapes))
            (path (cadr entry))
            (filled (> (ly:grob-property grob 'duration-log) 1))
            (stencil (make-path-stencil path 0.12 1 1 filled)))
       (ly:stencil-translate-axis stencil (- (car (ly:stencil-extent stencil X))) X))))
'''
Path('resources/shapes/noteheads.ily').write_text(scm)
head='''\\version "2.26.0"
\\include "../../resources/shapes/noteheads.ily"
#(set-global-staff-size 22)
\\paper { paper-width = 420\\mm paper-height = 297\\mm landscape = ##f indent = 0\\mm }
\\header { title = "Solfeggio4Kids — nine octave shapes" subtitle = "Vector engraving study: stems, beams, chords and independent voices" tagline = ##f }
'''
colors=['0.914 0.294 0.294','0.949 0.569 0.208','0.949 0.824 0.208','0.365 0.231 0.157','0.188 0.494 0.4','0.275 0.22 0.541','0.22 0.482 0.816']
def n(i,pitch,d):
    id,_,y=shapes[i]
    return f"\\tweak stencil #(cs-notehead '{id}) \\tweak stem-attachment #'(1 . {y}) \\tweak color #(rgb-color {colors['cdefgab'.index(pitch[0])]}) {pitch}{d}"
# Every shape in rhythmic contexts, both clefs and both stem directions.
scores=[]
for i,(id,_,_) in enumerate(shapes[:9]):
    notes=n(i,"c'",'4')+' '+n(i,"d'",'2')+' '+n(i,"e'",'4')+' | '+n(i,"c'",'1')+' | '+n(i,"c'",'8')+'[ '+n(i,"d'",'8')+' '+n(i,"e'",'16')+' '+n(i,"f'",'16')+' '+n(i,"g'",'8')+'] '+n(i,"c'",'2')+' |'
    chord='<'+n(i,"c'",'')+' '+n((i+1)%9,"c''",'')+' '+n((i+2)%9,"g''",'')+'>2 r2 |'
    scores.append(f'''\\score {{
\\new PianoStaff <<
  \\new Staff << \\new Voice {{ \\clef treble \\time 4/4 \\mark \\markup "{i}: {id}" \\voiceOne {notes} {chord} }} \\new Voice {{ \\voiceTwo c'1 | g1 | e'1 | c'1 | }} >>
  \\new Staff << \\new Voice {{ \\clef bass \\voiceTwo {notes} {chord} }} \\new Voice {{ \\voiceOne c2 g | e g | c g | c1 | }} >>
>> \\layout {{ ragged-right = ##f }} }}
''')
Path('tests/fixtures/engraving-study.ly').write_text(head+''.join(scores))
