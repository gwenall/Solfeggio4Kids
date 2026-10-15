# Une jeune fillette — voix supérieure de la source

**Essai non validé pour la partition demandée.** Cette version Denemo a une
armure sans bémol et contient des dièses ; l'utilisateur attend une autre
édition à un bémol. Les fichiers ci-dessous sont conservés pour comparaison.
Ils ne constituent pas une transcription acceptée de sa partition. L'édition
exacte reste à confirmer avant toute nouvelle correction musicale.

Cette version suit la dernière demande : conserver uniquement la partie
supérieure de la [partition Denemo de Richard Shann](https://www.denemo.org/~rshann/DenemoScores/anon/UneJeuneFillette.denemo.gz)
et la rendre en couleur. Elle remplace la reconstruction assistée par la photo
pour ce travail.

- [MIDI, 47 notes](../tests/fixtures/une-jeune-fillette-main-droite.mid)
- [Partition colorée PDF](../tests/artifacts/une-jeune-fillette-main-droite.pdf)
- [SVG vectoriel](../tests/artifacts/une-jeune-fillette-main-droite.svg)
- [Aperçu](../tests/artifacts/une-jeune-fillette-main-droite.png)
- [MusicXML](../tests/artifacts/une-jeune-fillette-main-droite.musicxml)
- [Rapport de conversion](../tests/artifacts/une-jeune-fillette-main-droite.json)

## Fidélité à la source

Les neuf mesures de données de la première voix, nommée « Treble Recorder »
dans le fichier, sont conservées dans leur intégralité : les 47 hauteurs et
durées encodées, la levée en croche, les valeurs pointées, les doubles croches,
les Fa♯ et Sol♯ et le tempo noire = 110. La deuxième voix, « Continuo », est
exclue. Cette voix supérieure est la partie mélodique retenue pour la main droite.

Les hauteurs sont celles stockées dans la source, Mi4–Mi5 ; l'option séparée
de transposition à l'impression `\transpose c g` n'est pas appliquée. Aucune
transposition vers le registre de la photo ni augmentation des durées n'est
effectuée. Les notes écrites sont jouées une seule fois ; les signes de reprise
de la source ne sont pas reproduits. La levée est précédée de trois temps et
demi de silence pour l'aligner dans une mesure complète du modèle actuel.

## Rendu et reproduction

Le profil `first-steps` conserve le 4/4 en chiffres, les couleurs, les formes
d'octave, les contours épais et transparents des blanches et des rondes et le
titre sur la première page. La disposition utilise trois mesures par système.

```sh
python3 scripts/generate-fixtures.py
target/debug/solfeggio4kids convert tests/fixtures/une-jeune-fillette-main-droite.mid \
  --profile first-steps --title 'Une jeune fillette' --mode single \
  --song-overrides tests/artifacts/photo-layout.toml \
  --output tests/artifacts/une-jeune-fillette-main-droite.pdf --also-svg \
  --report tests/artifacts/une-jeune-fillette-main-droite.json
```

LilyPond 2.26+ est nécessaire pour les exports PDF/SVG. La génération des MIDI
et les tests de conservation des notes fonctionnent hors ligne. Le relevé de
la première voix a aussi été comparé directement aux 47 notes du XML Denemo.
