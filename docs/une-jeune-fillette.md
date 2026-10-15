# Une jeune fillette — transcription reconstituée

Version antérieure conservée pour comparaison. La demande suivante utilise
directement la [voix supérieure complète de la source](une-jeune-fillette-main-droite.md).

La photographie `21069.jpg` est un brouillon approximatif. Le résultat est une
**reconstruction musicale assistée par une partition existante**, et non une
copie certaine de toutes les notes manuscrites. Le MIDI contient aussi une
annotation signalant cette distinction.

## Fichiers à utiliser

| Version | MIDI | Partition colorée |
| --- | --- | --- |
| Travail : les deux sections une seule fois, 36 notes | [MIDI](../tests/fixtures/une-jeune-fillette.mid) | [PDF A4 paysage, 2 pages](../tests/artifacts/une-jeune-fillette.pdf) |
| Écoute : deux passages de chaque section, 72 notes | [MIDI avec reprises](../tests/fixtures/une-jeune-fillette-reprises.mid) | [PDF avec reprises développées](../tests/artifacts/une-jeune-fillette-reprises.pdf) |

La version de travail possède aussi des [SVG, page 1](../tests/artifacts/une-jeune-fillette-1.svg)
et [page 2](../tests/artifacts/une-jeune-fillette-2.svg), une
[prévisualisation](../tests/artifacts/une-jeune-fillette-1.png), un
[MusicXML](../tests/artifacts/une-jeune-fillette.musicxml) et le
[rapport musical](../tests/artifacts/une-jeune-fillette.json).

## Lecture et choix musicaux

Le registre Do4–Do5, l'armure à trois bémols et le début Do–Fa–Sol–La♭–Fa
proviennent de la photographie. La mélodie a été comparée au
[fichier Denemo de Richard Shann](https://www.denemo.org/~rshann/DenemoScores/anon/UneJeuneFillette.denemo.gz),
répertorié dans son [catalogue](https://www.denemo.org/~rshann/DenemoScores/Index.pdf).
Seule la mélodie traditionnelle est reprise, sans son accompagnement moderne.
Les fichiers de cette édition ne sont pas redistribués ici.

Sa mélodie stockée est transposée quatre demi-tons plus bas ; ses valeurs sont
doublées pour obtenir le départ en noires de la photo. Les mesures sont
réparties en **4/4 explicite**. La section initiale est présentée une seule fois
dans la version de travail ; les reprises sont développées dans l'autre MIDI.

| Passage manuscrit | Décision de reconstruction |
| --- | --- |
| Départ et durées sans métrique clairement lisible | Do4 en levée au quatrième temps, précédé de trois temps de silence. Tempo de travail supposé : noire = 100, absent de la photo. |
| Fin de première ligne, hauteurs et remplissage de certaines têtes ambigus | Retour Do4–Do4–Fa4–Sol4–Do4 de la source retenu. Cela diffère d'une lecture littérale des têtes proches de Fa4 sur le brouillon. |
| Petit trait après les deux Do5 de la deuxième ligne | Si♭4, puis La♭4 et Sol4 ; durées pointées rétablies d'après la source. Les deux Sol4 précédant le retour sur La♭4 suivent également cette version. |
| Descente de fin de deuxième ligne | Sol4–Fa4–Mi♭4–Ré4–Do4 ; Ré reste naturel avec cette armure. |
| Dernière ligne particulièrement approximative | La cadence de la source Do4–Ré4–Fa4–Fa4–Mi♮4–Fa4 est retenue ; elle n'est pas identique à la lecture possible Do4–Do4–Ré4–Fa4–Fa4–Ré4–Fa4 de la photo. |

L'armure conserve Si♭, Mi♭ et La♭ ; le Mi naturel final apparaît avec un bécarre.
Le champ majeur du MIDI sert à encoder ces trois bémols : il ne constitue pas
une analyse de la tonalité modale de l'air. Les éventuels silences de fin
complètent les mesures de 4/4. Le modèle actuel ne représente pas les levées
incomplètes ni les signes de reprise : ils sont explicités par des silences et
des notes répétées.

## Rendu et reproduction

Le profil `first-steps` conserve les ovales horizontaux sans inclinaison, les
contours épais et transparents des blanches/rondes et les carrés rouges du Do5.
Les bémols héritent des couleurs de leur note : La♭ violet, Si♭ bleu, Mi♭ jaune.
Le titre figure uniquement sur la première page. Trois mesures par système
permettent de conserver de grandes portées sur deux feuilles A4.

```sh
python3 scripts/generate-fixtures.py
target/debug/solfeggio4kids convert tests/fixtures/une-jeune-fillette.mid \
  --profile first-steps --title 'Une jeune fillette' --mode single \
  --song-overrides tests/artifacts/photo-layout.toml \
  --output tests/artifacts/une-jeune-fillette.pdf --also-svg \
  --report tests/artifacts/une-jeune-fillette.json
```

LilyPond 2.26+ doit être disponible, ou son exécutable indiqué dans
`SOLFEGGIO4KIDS_LILYPOND`. `python3 scripts/render-examples.py` régénère aussi
ces deux versions. Les tests d'intégration vérifient la conservation des notes,
de la levée et des durées, l'armure, les bémols et le Mi naturel de la cadence.
Le PDF de travail a été contrôlé : deux pages vectorielles, aucune image
incorporée et polices intégrées. Cela valide le traitement de cette
reconstruction par Solfeggio4Kids, pas une transcription photographique certaine.
