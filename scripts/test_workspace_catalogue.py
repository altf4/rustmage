"""A newly appended identity must not invalidate unrelated set/engine sources."""
import copy
import json
from pathlib import Path
import unittest
import link_catalogue


class WorkspaceCatalogueTests(unittest.TestCase):
    def test_new_physical_identity_after_tokens_keeps_engine_and_old_sets_stable(self):
        metadata, records, version = link_catalogue.load()
        before = link_catalogue.render(metadata, records, version)
        metadata = copy.deepcopy(metadata)
        records = dict(records)
        card = dict(metadata['cards'][4])
        index = len(metadata['cards'])
        card.update(index=index, name='Workspace Registry Probe', oracle_id=None,
                    module=f'card_{index}', path='cache_probe/registry_probe.rs', set='cache_probe')
        metadata['cards'].append(card)
        metadata['colors'].append(metadata['colors'][4])
        metadata['physical_count'] += 1
        metadata['aliases'] = sorted(metadata['aliases'] + [['Workspace Registry Probe', index]])
        records[index] = dict(complete=True, relative='src/card_definitions/cache_probe/registry_probe.rs')
        after = link_catalogue.render(metadata, records, 'changed-catalogue')
        root = link_catalogue.ROOT
        for path, original in before.items():
            if path.is_relative_to(root/'crates/engine') or path.is_relative_to(root/'crates/cards'):
                self.assertEqual(after[path], original, str(path))
        report = json.loads(after[root/'data/standard/coverage.json'])
        self.assertTrue(any(c['name'] == card['name'] and c['implemented'] for c in report['cards']))
        self.assertIn(f'Card::from_catalogue_id({index}),', after[root/'src/generated/catalogue.rs'])
        self.assertIn(root/'crates/cards/cache_probe/Cargo.toml', after)
        self.assertIn('rustmage-cards-cache-probe = ', after[root/'crates/catalogue/Cargo.toml'])
        self.assertEqual(before[root/'src/catalogue.rs'], after[root/'src/catalogue.rs'])

    def test_bestow_has_an_aura_identity_but_no_second_deck_entry(self):
        metadata, records, _ = link_catalogue.load()
        parent = next(c for c in metadata['cards'] if c['name'] == 'Ivy Elemental')
        aura_id = len(metadata['cards'])
        aura = dict(parent, category='bestow_face', index=aura_id, standard_legal=False,
                    module=f'card_{aura_id}', path='synthetic/bestow_ivy_elemental.rs',
                    type_line='Enchantment — Aura', kind=32)
        metadata['cards'].append(aura)
        metadata['colors'].append(metadata['colors'][parent['index']])
        records[aura_id] = dict(records[parent['index']], catalogue_id=aura_id)
        with self.assertRaisesRegex(ValueError, 'synthetic factory alias'):
            link_catalogue.validate_synthetic_aliases(metadata)
        metadata['aliases'] = sorted(metadata['aliases'] + [['@bestow/ivy-elemental', aura_id]])
        output = link_catalogue.render(metadata, records, 'bestow-fixture')
        root = link_catalogue.ROOT
        assembly = output[root/'src/generated/catalogue.rs']
        self.assertIn(f'{aura_id} => Some("@bestow/ivy-elemental")', assembly)
        self.assertNotIn(f'Card::from_catalogue_id({aura_id}),', assembly)
        self.assertEqual(dict(metadata['aliases'])['Ivy Elemental'], parent['index'])
        self.assertIn(f"RULES.extras.bestow_parent, Some(card) if card.index() == {parent['index']}",
                      output[root/'crates/cards/synthetic/src/lib.rs'])
        self.assertIn(f'RULES.extras.bestow, Some((card, _)) if card.index() == {aura_id}',
                      output[root/'crates/cards/iko/src/lib.rs'])

    def test_prototype_inset_keeps_the_physical_name_and_one_deck_identity(self):
        metadata, records, _ = link_catalogue.load()
        parent = next(c for c in metadata['cards'] if c['name'] == 'Meteor Golem')
        inset_id = len(metadata['cards'])
        inset = dict(parent, category='prototype_face', index=inset_id, standard_legal=False,
                     module=f'card_{inset_id}', path='fdn/meteor_golem_prototype.rs')
        metadata['cards'].append(inset)
        metadata['colors'].append(2)
        records[inset_id] = dict(records[parent['index']], catalogue_id=inset_id)
        with self.assertRaisesRegex(ValueError, 'synthetic factory alias'):
            link_catalogue.validate_synthetic_aliases(metadata)
        metadata['aliases'] = sorted(metadata['aliases'] + [['@prototype/Meteor Golem', inset_id]])
        output = link_catalogue.render(metadata, records, 'prototype-fixture')
        assembly = output[link_catalogue.ROOT/'src/generated/catalogue.rs']
        self.assertIn(f'{inset_id} => Some("@prototype/Meteor Golem")', assembly)
        self.assertNotIn(f'Card::from_catalogue_id({inset_id}),', assembly)
        names = dict(metadata['aliases'])
        self.assertEqual(names['Meteor Golem'], parent['index'])


if __name__ == '__main__':
    unittest.main()
