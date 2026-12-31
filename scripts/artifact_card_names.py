#!/usr/bin/env python3
"""Verify and pack frozen Oracle artifact card names without network access."""
import hashlib
import json
from pathlib import Path

try:
    from . import land_card_names
except ImportError:
    import land_card_names

ROOT = Path(__file__).resolve().parents[1]


def render(root=ROOT):
    return render_kind(root, 'Artifact')


def render_kind(root, kind):
    label = kind.lower()
    facts = f'{label}-card-name-facts.json'
    data = root / 'data'
    record = json.loads((data / f'{label}-card-names-source.json').read_text())
    standard = json.loads((data / 'standard/cards.json').read_text())
    if record['schema'] != 1:
        raise ValueError(f'unknown {label}-name provenance version')
    for field, filename in (
        ('facts_sha256', facts),
        ('selectable_names_sha256', 'card-names.txt'),
        ('interchangeable_names_sha256', 'interchangeable-card-names.tsv'),
    ):
        if record[field] != land_card_names.sha(data / filename):
            raise ValueError(f'stale {label}-name input: {filename}')
    if record['standard_cards_sha256'] != standard['cards_sha256']:
        raise ValueError(f'stale Standard {label}-name supplement')
    names = land_card_names.derive_kind(root, facts, {kind})
    packed = ''.join(name + '\n' for name in names)
    if (len(names) != record['name_count']
            or hashlib.sha256(packed.encode()).hexdigest() != record['packed_sha256']):
        raise ValueError(f'{label} names differ from the pinned Oracle face metadata')
    return packed


if __name__ == '__main__':
    packed = render()
    if (ROOT / 'data/artifact-card-names.txt').read_text(encoding='utf-8') != packed:
        raise SystemExit('stale artifact-name table')
    print(json.dumps({'artifact_names': len(packed.splitlines())}))
