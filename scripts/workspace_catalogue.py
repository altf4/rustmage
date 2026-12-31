"""Emit immutable per-set metadata and the public assembly; never parse card rules."""
from collections import defaultdict
from pathlib import Path
import re
import json

try:
    from . import land_card_names, oracle_facts
except ImportError:
    import land_card_names, oracle_facts


def color_identity_masks(facts, metadata):
    """Use the frozen physical card identity across faces, including rules-only symbols."""
    masks = []
    for card in metadata['cards']:
        if card['category'] != 'physical':
            masks.append(0)
        elif card['oracle_id'] is None:
            # Legacy test cards only have printed single-color costs.
            masks.append(metadata['colors'][card['index']])
        else:
            identity = facts[card['oracle_id']]['color_identity']
            masks.append(sum(1 << 'WUBRG'.index(color) for color in set(identity)))
    return masks


def render(root, metadata, records, version, definition_lines, legacy_catalogue, coverage):
    cards = metadata['cards']
    facts, _ = oracle_facts.load(root)
    # These aliases are rule vocabulary already used by the engine. New identities
    # append to the catalogue instead of renumbering compiled intrinsic aliases.
    intrinsic = re.findall(r'pub const (\w+): Card = Card\((\d+)\)',
                           (root/'crates/engine/src/catalogue.rs').read_text(encoding='utf-8'))
    for name, index in intrinsic:
        if metadata['constants'].get(name) != int(index):
            raise ValueError('intrinsic Card alias changed; preserve existing catalogue IDs: ' + name)
    grouped = defaultdict(list)
    split_halves = defaultdict(dict)
    bestow_ids = {card['oracle_id']: card['index'] for card in cards if card['category'] == 'bestow_face'}
    prototype_ids = {card['oracle_id']: card['index'] for card in cards if card['category'] == 'prototype_face'}
    physical_ids = {card['oracle_id']: card['index'] for card in cards if card['category'] == 'physical'}
    for card in cards:
        if card['category'] == 'split_face':
            face = records[card['index']]['oracle_face']
            split_halves[face['oracle_id']][face['index']] = card['index']
    for card in cards:
        grouped[card['path'].split('/')[0]].append(card)
    outputs = {}
    accessors = ['// Generated shared rule vocabulary/accessors; no card catalogue data.',
                 '#[rustfmt::skip]', 'pub const CREATURE_TYPES: &[&str] = &[',
                 *('    '+json.dumps(name)+',' for name in metadata['creature_types']), '];']
    for name, result in [('back_face', 'Option<Card>'), ('face_parent', 'Option<Card>'),
                         ('physical_identity', "Option<&'static str>"),
                         ('token_info', "Option<&'static TokenInfo>"),
                         ('emblem_info', "Option<&'static EmblemInfo>")]:
        accessors.append(f'pub(super) fn {name}(card: Card) -> {result} {{ (catalogue().{name})(card) }}')
    accessors += [f"pub(super) fn {field}(card: Card) -> {ty} {{ super::authored::extras(card).{field} }}"
                  for field, ty in metadata['helper_interface']]
    outputs[root/'crates/engine/src/catalogue_accessors.rs'] = '\n'.join(accessors)+'\n'
    dependencies = []
    definition_refs, rule_refs = {}, {}
    for code, members in sorted(grouped.items()):
        package = 'rustmage-cards-' + code.replace('_', '-')
        alias = package.replace('-', '_')
        directory = root/'crates/cards'/code
        outputs[directory/'Cargo.toml'] = f'''# Generated package linkage; edit src/card_definitions/{code}/.
[package]
name = "{package}"
version = "0.1.0"
edition = "2024"
license = "MIT"
publish = false
[lib]
test = false
doctest = false
[dependencies]
rustmage-card-types = {{ path = "../../engine/card-types", version = "=0.1.0" }}
'''
        if code == 'synthetic':
            outputs[directory/'Cargo.toml'] += '\n[features]\ntest-support = ["rustmage-card-types/test-support"]\n'
        dependencies.append(f'{package} = {{ path = "../cards/{code}", version = "=0.1.0" }}')
        lines = ['// Generated module links and metadata, never rule behavior.',
                 '#![allow(unused_imports)]', 'use rustmage_card_types::engine;', '#[rustfmt::skip]', 'mod cards {',
                 # Older definitions explicitly name rustmage_core in their constants.
                 'use rustmage_card_types as rustmage_core;',
                 'pub use rustmage_card_types::cards::*;',
                 'pub type Card = rustmage_card_types::Card;',
                 '#[allow(dead_code, non_snake_case)]',
                 'pub const fn Card(index: u16) -> Card { Card::from_catalogue_id(index) }',
                 'use rustmage_card_types::cards::authored::{CardRules, CardExtras, generic, one, object};',
                 'mod authored {', 'use super::*;']
        for card in members:
            lines += [f'pub(super) mod {card["module"]} {{',
                      'use crate::cards::*;',
                      'use crate::cards::InitialCounters as Counters;',
                      'use super::{CardRules, CardExtras, generic, one, object};',
                      f'include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/card_definitions/{card["path"]}"));',
                      'const _: () = assert!(' +
                      ('matches!(RULES.extras.has_rules_abilities, Some(false))' if records[card['index']].get('has_rules_abilities') is False
                       else '!matches!(RULES.extras.has_rules_abilities, Some(false))') +
                      ', "authored ability-presence fact differs from provenance");']
            if records[card['index']]['complete']:
                oracle_id = card['oracle_id']
                if card['category'] == 'physical' and 'back_face' in card:
                    # Only a modal back can be chosen as a normal cast. A
                    # transforming back also uses its front's mana value.
                    layout = facts[oracle_id]['layout']
                    if layout not in ('transform', 'modal_dfc'):
                        raise ValueError('unexpected double-faced layout: ' + card['name'])
                    check = 'RULES.extras.transforming_double_face'
                    if layout == 'modal_dfc':
                        check = '!' + check
                    lines.append(f'const _: () = assert!({check}, "double-faced layout differs from provenance");')
                if card['category'] == 'bestow_face':
                    parent = physical_ids[oracle_id]
                    lines.append(f'const _: () = assert!(matches!(RULES.extras.bestow_parent, Some(card) if card.index() == {parent}) && RULES.extras.bestow.is_none(), "bestow parent differs from provenance");')
                elif card['category'] == 'physical' and oracle_id in bestow_ids:
                    aura = bestow_ids[oracle_id]
                    lines.append(f'const _: () = assert!(matches!(RULES.extras.bestow, Some((card, _)) if card.index() == {aura}) && RULES.extras.bestow_parent.is_none(), "bestow spell differs from provenance");')
                elif card['category'] == 'prototype_face':
                    parent = physical_ids[oracle_id]
                    lines.append(f'const _: () = assert!(matches!(RULES.extras.prototype_parent, Some(card) if card.index() == {parent}) && RULES.extras.prototype.is_none(), "prototype parent differs from provenance");')
                elif card['category'] == 'physical' and oracle_id in prototype_ids:
                    inset = prototype_ids[oracle_id]
                    lines.append(f'const _: () = assert!(matches!(RULES.extras.prototype, Some(card) if card.index() == {inset}) && RULES.extras.prototype_parent.is_none(), "prototype inset differs from provenance");')
                elif card['category'] == 'split_face':
                    parent = physical_ids[oracle_id]
                    lines.append(f'const _: () = assert!(matches!(RULES.extras.split_parent, Some(parent) if parent.index() == {parent}), "split face parent differs from provenance");')
                elif card['category'] == 'physical' and oracle_id in split_halves:
                    left = split_halves[oracle_id][0]
                    right = split_halves[oracle_id][1]
                    lines.append(f'const _: () = assert!(matches!(RULES.extras.split_faces, Some([left, right]) if left.index() == {left} && right.index() == {right}), "split faces differ from provenance");')
            lines.append('}')
        lines += ['}', '#[rustfmt::skip]', f'pub static ENTRIES: [CatalogueEntry; {len(members)}] = [']
        for offset, card in enumerate(members):
            definition = definition_lines[card['index']].strip().removesuffix(',')
            lines.append(f'CatalogueEntry {{ definition: {definition}, rules: &authored::{card["module"]}::RULES }},')
            definition_refs[card['index']] = f'&{alias}::ENTRIES[{offset}].definition'
            rule_refs[card['index']] = f'{alias}::ENTRIES[{offset}].rules'
        lines += ['];', '}', 'pub use cards::ENTRIES;']
        outputs[directory/'src/lib.rs'] = '\n'.join(lines) + '\n'
    outputs[root/'crates/catalogue/Cargo.toml'] = '''# Generated by scripts/link_catalogue.py.
[package]
name = "rustmage-catalogue"
version = "0.1.0"
edition = "2024"
license = "MIT"
publish = false

[lib]
test = false
doctest = false

[dependencies]
rustmage-card-types = { path = "../engine/card-types", version = "=0.1.0" }
''' + '\n'.join(dependencies) + '\n'
    # All generated identity tables belong to the catalogue, independent of gameplay.
    suffix = legacy_catalogue[legacy_catalogue.index('pub(super) fn back_face'):legacy_catalogue.index('#[allow(non_upper_case_globals)]')]
    suffix = suffix.replace('pub(super)', 'pub(crate)')
    suffix = re.sub(r'\bCard\((\d+)\)', r'Card::from_catalogue_id(\1)', suffix)
    colors = repr(metadata['colors'])
    all_ids = [c['index'] for c in [card for card in cards if card['category']=='physical'] if records[c['index']]['complete']]
    lines = ['// Generated assembly. Per-set behavior is compiled independently.',
             'use rustmage_card_types::cards::*;', 'use rustmage_card_types::cards::generated::Catalogue;',
             f'pub const CATALOGUE_VERSION: &str = "{version}";',
             '#[rustfmt::skip]', f'static COLORS: [u8; {len(cards)}] = {colors};',
             '#[rustfmt::skip]', f'static COLOR_IDENTITIES: [u8; {len(cards)}] = {color_identity_masks(facts, metadata)};',
             '#[rustfmt::skip]', f'static DEFINITIONS: [&Definition; {len(cards)}] = [',
             *(definition_refs[c['index']] + ',' for c in cards), '];',
             '#[rustfmt::skip]', f'static RULES: [&rustmage_card_types::cards::authored::CardRules; {len(cards)}] = [',
             *(rule_refs[c['index']] + ',' for c in cards), '];',
             '#[rustfmt::skip]', 'static SUPPORTED: &[Card] = &[',
             *(f'Card::from_catalogue_id({i}),' for i in all_ids), '];', suffix,
             'pub const CATALOGUE: Catalogue = Catalogue {',
             'version: CATALOGUE_VERSION, colors: &COLORS, color_identities: &COLOR_IDENTITIES, definitions: &DEFINITIONS,',
             'names: &NAME_INDEX, rules: &RULES, supported: SUPPORTED,',
             'back_face, face_parent, physical_identity, token_info, emblem_info,',
             'card_names: include_str!("../../data/card-names.txt"),',
             'land_names: include_str!("../../data/land-card-names.txt"),',
             'artifact_names: include_str!("../../data/artifact-card-names.txt"),',
             'creature_names: include_str!("../../data/creature-card-names.txt"),',
             'basic_land_names: ' + json.dumps('\n'.join(land_card_names.derive(root, basic=True))) + ',',
             'interchangeable_names: include_str!("../../data/interchangeable-card-names.tsv"),',
             'outside_names: include_str!("../../data/outside-card-names.tsv"),', '};']
    outputs[root/'src/generated/catalogue.rs'] = '\n'.join(lines) + '\n'
    outputs[root/'src/catalogue.rs'] = '''pub use rustmage_catalogue::CATALOGUE_VERSION;

// SAFETY: this assembly supplies the single immutable registry declared by
// rustmage-card-types, using the same exact-version catalogue type.
#[unsafe(export_name = "__rustmage_catalogue_v4_0_1_0")]
static LINKED_CATALOGUE: rustmage_core::cards::generated::Catalogue = rustmage_catalogue::CATALOGUE;
'''
    outputs[root/'data/standard/coverage.json'] = coverage
    return outputs
