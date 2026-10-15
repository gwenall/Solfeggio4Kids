#!/usr/bin/env python3
"""Render reviewable examples through the real CLI. Run cargo build -p solfeggio4kids-cli first."""
from pathlib import Path
import os
import shutil
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[1]
os.chdir(ROOT)
config_home = tempfile.TemporaryDirectory(prefix='solfeggio4kids-examples-')
os.environ['XDG_CONFIG_HOME'] = config_home.name
cli = ROOT / 'target/debug/solfeggio4kids'
backend = os.environ.get('SOLFEGGIO4KIDS_LILYPOND', 'lilypond')
artifacts = ROOT / 'tests/artifacts'
artifacts.mkdir(exist_ok=True)
for name, mode, preset, paper in [
    ('baa-baa-black-sheep', 'single', 'large', 'A4'),
    ('baa-baa-black-sheep-reference', 'single', 'large', 'A4'),
    ('two-hand-piano', 'grand', 'intermediate', 'A4'),
    ('nine-octaves', 'grand', 'large', 'A3'),
    ('dotted-tuplets', 'single', 'intermediate', 'A4'),
    ('dense-mixed-chords', 'grand', 'intermediate', 'A4'),
]:
    common = [str(cli), 'convert', f'tests/fixtures/{name}.mid', '--profile', 'original-piano',
              '--mode', mode, '--preset', preset, '--paper', paper]
    # A changed page count must not leave obsolete numbered pages behind.
    for old in artifacts.glob(name + '*.svg'):
        old.unlink()
    subprocess.run(common + ['--output', f'tests/artifacts/{name}.pdf', '--also-svg',
                            '--report', f'tests/artifacts/{name}.json'], check=True)
    subprocess.run(common + ['--output', f'tests/artifacts/{name}.musicxml'], check=True)
    subprocess.run(common + ['--output', f'tests/artifacts/{name}.ly'], check=True)
for name, input_name, title, overrides in [
    ('baa-baa-black-sheep-first-steps', 'baa-baa-black-sheep-reference', 'Ba ba Black Sheep', []),
    ('baa-baa-black-sheep-photo-style', 'baa-baa-black-sheep-reference', 'Ba ba Black Sheep', ['--song-overrides', 'tests/artifacts/photo-layout.toml']),
    ('notehead-readability', 'notehead-readability', 'Notehead readability', []),
    ('une-jeune-fillette', 'une-jeune-fillette', 'Une jeune fillette', ['--song-overrides', 'tests/artifacts/photo-layout.toml']),
    ('une-jeune-fillette-reprises', 'une-jeune-fillette-reprises', 'Une jeune fillette', ['--song-overrides', 'tests/artifacts/photo-layout.toml']),
    ('une-jeune-fillette-main-droite', 'une-jeune-fillette-main-droite', 'Une jeune fillette', ['--song-overrides', 'tests/artifacts/photo-layout.toml']),
]:
    common = [str(cli), 'convert', f'tests/fixtures/{input_name}.mid',
              '--profile', 'first-steps', '--title', title] + overrides
    for old in artifacts.glob(name + '*.svg'):
        old.unlink()
    subprocess.run(common + ['--output', f'tests/artifacts/{name}.pdf', '--also-svg',
                            '--report', f'tests/artifacts/{name}.json'], check=True)
    subprocess.run(common + ['--output', f'tests/artifacts/{name}.ly'], check=True)
    subprocess.run(common + ['--output', f'tests/artifacts/{name}.musicxml'], check=True)
subprocess.run([backend, '-dno-point-and-click', '-o', 'tests/artifacts/engraving-study',
                'tests/fixtures/engraving-study.ly'], check=True)
subprocess.run([backend, '--svg', '-dbackend=svg', '-dno-point-and-click', '-o',
                'tests/artifacts/engraving-study', 'tests/fixtures/engraving-study.ly'], check=True)
for preset in ['beginner', 'compact', 'first-steps']:
    subprocess.run([str(cli), 'profiles', 'export', preset, f'resources/presets/{preset}.toml'], check=True)
print('Examples and complete intermediate-score reports are in tests/artifacts/.')
