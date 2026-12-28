#!/usr/bin/env python3
"""Derive and verify the pinned Oracle land-name pool without network access.

This handles immutable names/type metadata only; it does not compile behavior.
"""
import hashlib
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def standard_faces(root):
    # The paper-wide snapshots can predate a newly pinned Standard set.
    standard = json.loads((root/'data/standard/cards.json').read_text())
    for card in standard['cards']:
        yield from card.get('card_faces') or [card]


def derive_kind(root, snapshot, required):
    facts = json.loads((root/'data'/snapshot).read_text())
    if facts['schema'] != 1:
        raise ValueError('unknown card-name source snapshot version: ' + snapshot)
    selectable = set((root/'data/card-names.txt').read_text().splitlines())
    names = {face['name'] for card in facts['cards'] for face in card['faces']
             if required.issubset(face['type_line'].split(' — ')[0].split())}
    names.update(face['name'] for face in standard_faces(root)
                 if required.issubset(face['type_line'].split(' — ')[0].split()))
    # CR201.4d uses the chosen face's characteristics. CR201.4g identifies
    # interchangeable names, while the existing pool excludes cosmetic titles.
    pairs = [line.split('\t') for line in
             (root/'data/interchangeable-card-names.tsv').read_text().splitlines()]
    changed = True
    while changed:
        before = len(names)
        for pair in pairs:
            if any(name in names for name in pair):
                names.update(pair)
        changed = len(names) != before
    return sorted(names & selectable)


def derive(root=ROOT, *, basic=False):
    required = {'Basic', 'Land'} if basic else {'Land'}
    return derive_kind(root, 'land-card-name-facts.json', required)


def check(root=ROOT):
    record = json.loads((root/'data/land-card-names-source.json').read_text())
    facts = root/'data/land-card-name-facts.json'
    packed = root/'data/land-card-names.txt'
    if record['schema'] != 1 or record['facts_sha256'] != sha(facts):
        raise ValueError('land-name facts snapshot changed without provenance update')
    selectable = root/'data/card-names.txt'
    pool = selectable.read_text().splitlines()
    pins = json.loads((root/'data/card-names-source.json').read_text())
    if (pool != sorted(set(pool)) or pins['name_count'] != len(pool)
            or pins['packed_sha256'] != sha(selectable)):
        raise ValueError('invalid selectable card-name pool or provenance')
    standard = json.loads((root/'data/standard/cards.json').read_text())
    for source in (record, pins):
        supplement = source['standard_supplement']
        if (supplement['source'] != 'data/standard/cards.json'
                or supplement['cards_sha256'] != standard['cards_sha256']
                or supplement['as_of'] != standard['as_of']):
            raise ValueError('stale Standard supplement for selectable names')
    missing = {face['name'] for face in standard_faces(root)}.difference(pool)
    if missing:
        raise ValueError('missing selectable Standard names: ' + ', '.join(sorted(missing)))
    if record['selectable_names_sha256'] != sha(selectable):
        raise ValueError('selectable card names changed; refresh the land-name derivation')
    if record['interchangeable_names_sha256'] != sha(root/'data/interchangeable-card-names.tsv'):
        raise ValueError('interchangeable names changed; refresh the land-name derivation')
    expected = derive(root)
    if packed.read_text() != ''.join(name+'\n' for name in expected):
        raise ValueError('land card names differ from the pinned Oracle face metadata')
    if record['name_count'] != len(expected) or record['packed_sha256'] != sha(packed):
        raise ValueError('land-name pool checksum or count changed')
    return len(expected)


if __name__ == '__main__':
    print(json.dumps({'land_names': check()}))
