#!/usr/bin/env python3
"""Assemble pinned metadata and direct Rust modules. Never interpret rules text."""
import argparse, hashlib, json, re
try:
    from . import artifact_card_names, workspace_catalogue, oracle_facts
except ImportError:
    import artifact_card_names, workspace_catalogue
    import oracle_facts
from collections import Counter, defaultdict
from pathlib import Path
try:
    from . import link_outside_names
except ImportError:
    import link_outside_names
ROOT=Path(__file__).resolve().parents[1]
EMPTY_ORACLE_BODY_SHA256 = hashlib.sha256(b'').hexdigest()
def canonical(value):return json.dumps(value,ensure_ascii=False,sort_keys=True,separators=(',',':')).encode()
def quote(value):return json.dumps(value,ensure_ascii=False)
def boolean(value):return str(value).lower()
def physical_digest(metadata,card):
    return hashlib.sha256(canonical(dict(card=card,intrinsic_colors=metadata['colors'][card['index']]))).hexdigest()
def validate_spell_type(card):
    face = dict(card, **card.get('front_face', {}))
    type_line = face['type_line']
    if ' // ' in type_line:
        return  # Combined split-card characteristics have separate face records.
    types = type_line.partition(' — ')[0].split()
    expected = 8 if 'Instant' in types else 4 if 'Sorcery' in types else 0
    if face['kind'] & 12 != expected:
        raise ValueError('spell type differs from printed type line: ' + card['name'])

def validate_simple_mana_components(metadata, records):
    """Check fixed printed components, skipping hybrid and other special symbols."""
    checked = 0
    for card in metadata['cards']:
        if card['category'] not in ('physical', 'back_face', 'room_face', 'split_face', 'prototype_face', 'bestow_face') or not records[card['index']]['complete']:
            continue
        card = dict(card, **card.get('front_face', {}))
        cost = card['mana_cost']
        if not re.fullmatch(r'(?:\{(?:[0-9]+|[WUBRGCX])\})*', cost):
            continue
        colored, generic = [0] * 6, 0
        for symbol in re.findall(r'\{([^}]+)\}', cost):
            if symbol.isdecimal():
                generic += int(symbol)
            elif symbol != 'X':
                colored['WUBRGC'.index(symbol)] += 1
        if card['colored'] != colored or card['generic'] != generic:
            raise ValueError('fixed printed mana components changed: ' + card['name'])
        checked += 1
    return checked

def load(root=ROOT):
    metadata=json.loads((root/'data/catalogue-identities.json').read_text(encoding='utf-8'))
    if len(metadata['cards']) >= 65535 or any(card['index'] != i for i,card in enumerate(metadata['cards'])):
        raise ValueError('catalogue IDs must be contiguous and leave the source-less sentinel unused')
    if sum(card['category']=='physical' for card in metadata['cards']) != metadata['physical_count']:
        raise ValueError('physical_count must count physical identities, not imply a contiguous prefix')
    facts,standard_ids=oracle_facts.load(root)
    meld_results = {oracle_id for oracle_id, card in facts.items()
                    if oracle_facts.is_meld_result(card)}
    for card in metadata['cards']:
        oracle_id = card['oracle_id']
        validate_spell_type(card)
        if card['category'] == 'meld_face' and (oracle_id not in meld_results or card['standard_legal']):
            raise ValueError('invalid nondeck meld face: ' + card['name'])
        if card['category'] == 'physical' and oracle_id:
            if oracle_id in meld_results:
                raise ValueError('meld result cannot be a physical card: ' + card['name'])
            if card['standard_legal'] != (oracle_id in standard_ids):
                raise ValueError('Standard legality differs from frozen inventory: ' + card['name'])
    identities = [c for c in metadata['cards']
                  if c['category'] in ('physical', 'meld_face') and c['oracle_id']]
    by_oracle = {c['oracle_id']: c for c in identities}
    if len(identities) != len(by_oracle):
        raise ValueError('duplicate physical Oracle identity or meld result in catalogue')
    by_id={c['index']:c for c in metadata['cards']}
    records={};fingerprint=bytearray(canonical(metadata))
    directory=root/'src/card_definitions'
    for path in sorted(directory.rglob('*.json')):
        record=json.loads(path.read_text(encoding='utf-8'))
        index=record.get('catalogue_id')
        card=by_id[index] if index is not None else by_oracle[record['oracle_id']]
        index=card['index']
        if index in records:raise ValueError('duplicate card definition: '+card['name'])
        if record['name']!=card['name'] or record.get('oracle_id')!=card['oracle_id']:raise ValueError('card identity changed: '+str(path))
        expected=directory/card['path']
        if path!=expected.with_suffix('.json'):raise ValueError('card must use pinned canonical set/path: '+card['path'])
        if card['facts_sha256']:
            if card['oracle_id'] not in facts:
                raise ValueError('missing pinned Oracle facts: '+card['name'])
            if record.get('facts_sha256')!=card['facts_sha256'] or hashlib.sha256(canonical(facts[card['oracle_id']])).hexdigest()!=card['facts_sha256']:raise ValueError('pinned facts changed: '+card['name'])
        if record.get('physical_metadata_sha256')!=physical_digest(metadata,card):raise ValueError('pinned physical metadata changed: '+card['name'])
        source=path.with_suffix('.rs')
        if not source.is_file():raise ValueError('missing typed Rust: '+str(source))
        if type(record.get('complete')) is not bool:raise ValueError('missing complete declaration: '+str(path))
        absence = record.get('has_rules_abilities')
        if absence is not None and type(absence) is not bool:
            raise ValueError('invalid authored ability-presence fact: '+card['name'])
        if absence is False and card['oracle_id']:
            oracle = facts[card['oracle_id']]
            face = oracle.get('card_faces', [oracle])[0]
            if card['category'] == 'back_face':
                face = oracle['card_faces'][1]
            has_body = (bool(face.get('oracle_text', '').strip())
                        or face.get('oracle_text_sha256', EMPTY_ORACLE_BODY_SHA256) != EMPTY_ORACLE_BODY_SHA256)
            if has_body or card['basic']:
                raise ValueError('abilityless fact contradicts pinned Oracle: '+card['name'])

        records[index]=dict(record,source=source,relative=source.relative_to(root).as_posix())
        fingerprint.extend(canonical(record));fingerprint.extend(source.read_bytes())
    if records.keys()!=by_id.keys():raise ValueError('missing card definitions: '+str(sorted(by_id.keys()-records.keys())))
    split_faces = defaultdict(list)
    prototypes = {}
    bestowed = {}
    aliases = dict(metadata.get('aliases', ()))
    for card in metadata['cards']:
        if 'front_face' in card:
            oracle = facts[card['oracle_id']]
            if oracle['layout'] not in ('modal_dfc', 'transform', 'adventure', 'prepare'): raise ValueError('face metadata requires modal DFC, adventure or prepare')
            face = oracle['card_faces'][0]
            if any(card['front_face'][key] != face[key] for key in ['name','mana_cost','type_line']): raise ValueError('front face facts changed')
            if oracle['layout'] in ('modal_dfc', 'transform'):
                back = by_id[card['back_face']]
                if back['face_parent'] != card['index'] or any(back[key] != oracle['card_faces'][1][key] for key in ['name','mana_cost','type_line']): raise ValueError('back face facts changed')
        record = records[card['index']]
        face_pin = record.get('oracle_face')
        if card['category'] == 'bestow_face':
            oracle_id = card['oracle_id']
            parent = by_oracle.get(oracle_id)
            if (parent is None or parent['category'] != 'physical'
                    or 'Bestow' not in parent['oracle_keywords']
                    or card['standard_legal'] or face_pin
                    or aliases.get(card['name']) != parent['index']
                    or any(key in card for key in ('front_face', 'back_face', 'face_parent'))
                    or card['type_line'] != 'Enchantment — Aura' or card['kind'] != 32
                    or any(card[key] != parent[key] for key in
                           ('name', 'set', 'mana_cost', 'legendary', 'facts_sha256'))
                    or metadata['colors'][card['index']] != metadata['colors'][parent['index']]
                    or record['complete'] != records[parent['index']]['complete']
                    or oracle_id in bestowed):
                raise ValueError('invalid bestow spell: ' + card['name'])
            bestowed[oracle_id] = card['index']
        if card['category'] == 'prototype_face':
            oracle_id = card['oracle_id']
            parent = by_oracle.get(oracle_id)
            if (parent is None or parent['category'] != 'physical'
                    or facts[oracle_id]['layout'] != 'prototype'
                    or card['standard_legal'] or face_pin
                    or aliases.get(card['name']) != parent['index']
                    or any(key in card for key in ('front_face', 'back_face', 'face_parent'))
                    or any(card[key] != parent[key] for key in
                           ('name', 'set', 'type_line', 'kind', 'legendary', 'oracle_keywords', 'facts_sha256'))
                    or record['complete'] != records[parent['index']]['complete']
                    or oracle_id in prototypes):
                raise ValueError('invalid prototype inset: ' + card['name'])
            prototypes[oracle_id] = card['index']
        split = card['category'] in ('room_face', 'split_face')
        if split:
            oracle_id = card['oracle_id']
            if (not face_pin or face_pin['oracle_id'] != oracle_id
                    or oracle_id not in by_oracle or card['standard_legal']
                    or facts[oracle_id]['layout'] != 'split'
                    or face_pin['index'] not in (0, 1)
                    or 'face_parent' in card or 'back_face' in card
                    or card['set'] != by_oracle[oracle_id]['set']):
                raise ValueError('invalid nondeck split face: ' + card['name'])
            oracle_faces = facts[oracle_id]['card_faces']
            is_room = all(face['type_line'] == 'Enchantment — Room' for face in oracle_faces)
            if is_room != (card['category'] == 'room_face'):
                raise ValueError('incorrect split face category: ' + card['name'])
            split_faces[oracle_id].append(face_pin['index'])
            if record['complete'] != records[by_oracle[oracle_id]['index']]['complete']:
                raise ValueError('split admission differs between card and face: ' + card['name'])
        if face_pin:
            face = facts[face_pin['oracle_id']]['card_faces'][face_pin['index']]
            if hashlib.sha256(canonical(face)).hexdigest() != face_pin['sha256']: raise ValueError('Oracle face pin changed')
            if split and any(card[key] != face[key] for key in ('name', 'mana_cost', 'type_line')):
                raise ValueError('split face facts changed: ' + card['name'])
    for oracle_id, card in by_oracle.items():
        if ('Bestow' in card['oracle_keywords'] and records[card['index']]['complete']
                and oracle_id not in bestowed):
            raise ValueError('missing bestow spell: ' + card['name'])
        if (facts[oracle_id]['layout'] == 'prototype' and records[card['index']]['complete']
                and oracle_id not in prototypes):
            raise ValueError('missing prototype inset: ' + card['name'])
        if facts[oracle_id]['layout'] != 'split':
            continue
        faces = split_faces.get(oracle_id, [])
        if (faces or records[card['index']]['complete']) and sorted(faces) != [0, 1]:
            raise ValueError('expected both pinned split faces: ' + card['name'])
    validate_simple_mana_components(metadata, records)
    fingerprint.extend((root/'crates/engine/src/card_definitions/mod.rs').read_bytes())
    return metadata,records,hashlib.sha256(fingerprint).hexdigest()

def bestow_identity(card):
    return '@bestow/' + re.sub(r'[^a-z0-9]+', '-', card['name'].lower()).strip('-')

def validate_synthetic_aliases(metadata):
    aliases = dict(metadata['aliases'])
    if len(aliases) != len(metadata['aliases']) or metadata['aliases'] != sorted(metadata['aliases']):
        raise ValueError('catalogue aliases must be unique and sorted')
    token_cards = [c for c in metadata['cards'] if c['category'] == 'token']
    if len(token_cards) != len(metadata['tokens']):
        raise ValueError('token metadata count mismatch')
    identities = [(token['factory_identity'], card['index'])
                  for card, token in zip(token_cards, metadata['tokens'])]
    identities.extend((card['name'], card['index']) for card in metadata['cards']
                      if card['category'] == 'emblem')
    identities.extend(('@prototype/' + card['name'], card['index']) for card in metadata['cards']
                      if card['category'] == 'prototype_face')
    identities.extend((bestow_identity(card), card['index']) for card in metadata['cards']
                      if card['category'] == 'bestow_face')
    for identity, index in identities:
        if aliases.get(identity) != index:
            raise ValueError('missing or incorrect synthetic factory alias: ' + identity)

def render(metadata,records,version):
    validate_synthetic_aliases(metadata)
    cards=metadata['cards'];n=len(cards)
    registry=['// Module links only. Edit the independent per-set Rust files.']
    for c in cards:
        name=c['module'];path=c['path']
        registry.extend([f'pub(super) mod {name} {{','    use crate::cards::*;', '    #[allow(unused_imports)]', '    use crate::cards::InitialCounters as Counters;', '    // Import only shared helpers: a sibling glob creates quadratic name resolution.', '    #[allow(unused_imports)]', '    use super::{CardRules, CardExtras, generic, one, object};',f'    include!("../card_definitions/{path}");','}'])
    registry.extend(['#[rustfmt::skip]',f'pub(super) static RULES: [&CardRules; {n}] = ['])
    registry.extend(f'    &{c["module"]}::RULES,'for c in cards)
    registry.extend(['];',"pub(super) fn mode_costs(card: Card) -> Option<&'static [ManaCost]> { RULES[card.index()].mode_costs }"])
    registry.append("pub(super) fn rules(card: Card) -> Option<&'static CardRules> { RULES.get(card.index()).copied() }")
    definition_lines={}
    lines=['// Metadata/module linkage only; card behavior lives in src/card_definitions/.',f'pub const CATALOGUE_VERSION: &str = "{version}";','#[rustfmt::skip]',f'pub(super) static COLORS: [u8; {n}] = {metadata["colors"]!r};','#[rustfmt::skip]',f'pub(super) static DEFINITIONS: [Definition; {n}] = [']
    for c in cards:
        r='authored::'+c['module']+'::RULES';complete=records[c['index']]['complete']
        c = dict(c, **c.get('front_face', {}))
        info='CardInfo { '+', '.join([f'name: {quote(c["name"])}',f'oracle_id: '+('Some('+quote(c['oracle_id'])+')'if c['oracle_id'] else 'None'),f'mana_cost: {quote(c["mana_cost"])}',f'type_line: {quote(c["type_line"])}','oracle_keywords: &['+', '.join(map(quote,c['oracle_keywords']))+']',f'standard_legal: {boolean(c["standard_legal"])}',f'legendary: {boolean(c["legendary"])}',f'implemented: {boolean(complete)}',f'keywords: {r}.keywords',f'deck_limit: {r}.deck_limit'])+' }'
        expr=[f'info: {info}',f'effect: {r}.checked_effect()'if complete else f'effect: {r}.effect',*[f'{f}: {r}.{f}'for f in ['triggers','activated','enters','entry']],f'kind: {c["kind"]}',f'basic: {boolean(c["basic"])}','mana_color: '+('None'if c['mana_color'] is None else f'Some({c["mana_color"]})'),f'colored: {c["colored"]!r}',f'generic: {c["generic"]}']
        definition_lines[c['index']]='    Definition { '+', '.join(expr)+' },'
        lines.append(definition_lines[c['index']])
    lines+= ['];']
    for key in ['back_face','face_parent']:
        lines.append(f'pub(super) fn {key}(card: Card) -> Option<Card> {{ match card.index() {{')
        lines.extend(f"{c['index']} => Some(Card({c[key]}))," for c in cards if key in c)
        lines.append('_ => None, } }')
    lines.append("pub(super) fn physical_identity(card: Card) -> Option<&'static str> { match card.index() {")
    lines.extend(f"{c['index']} => Some({quote(c['name'])})," for c in cards if 'front_face' in c)
    lines.extend(f"{c['index']} => Some({quote('@prototype/' + c['name'])}),"
                 for c in cards if c['category'] == 'prototype_face')
    lines.extend(f"{c['index']} => Some({quote(bestow_identity(c))}),"
                 for c in cards if c['category'] == 'bestow_face')
    lines.append('_ => None, } }')
    lines+= ['#[rustfmt::skip]' ,f'pub(super) static NAME_INDEX: [(&str,u16); {len(metadata["aliases"])}] = [']
    lines.extend(f'    ({quote(name)}, {index}),'for name,index in metadata['aliases']);lines.append('];')
    for k in ['token_base','emblem_base']:lines.append(f'#[allow(dead_code)] pub(super) const {k.upper()}: usize = {metadata[k]};')
    for key,ty in [('tokens','TokenInfo'),('emblems','EmblemInfo')]:
        lines+=['#[rustfmt::skip]',f'pub(super) static {key.upper()}: [{ty}; {len(metadata[key])}] = [']
        for obj in metadata[key]:lines.append('    '+ty+' { '+', '.join(k+': '+(quote(v)if isinstance(v,str)else str(v))for k,v in obj.items())+' },')
        lines.append('];')
    token_cards=[c for c in cards if c['category']=='token']
    if len(token_cards)!=len(metadata['tokens']):raise ValueError('token metadata count mismatch')
    for card,token in zip(token_cards,metadata['tokens']):
        if card['name'] not in (token['factory_identity'],token['name']):raise ValueError('token metadata identity mismatch: '+card['name'])
    lines.append("pub(super) fn token_info(card: Card) -> Option<&'static TokenInfo> { match card.index() {")
    lines.extend(f"    {c['index']} => Some(&TOKENS[{offset}])," for offset,c in enumerate(token_cards))
    lines.append("    _ => None, } }")
    emblem_cards=[c for c in cards if c['category']=='emblem']
    if len(emblem_cards)!=len(metadata['emblems']):raise ValueError('emblem metadata count mismatch')
    lines.append("pub(super) fn emblem_info(card: Card) -> Option<&'static EmblemInfo> { match card.index() {")
    lines.extend(f"    {c['index']} => Some(&EMBLEMS[{offset}])," for offset,c in enumerate(emblem_cards))
    lines.append("    _ => None, } }")
    all_ids=[c['index']for c in [card for card in cards if card['category']=='physical']if records[c['index']]['complete']]
    lines+=['#[allow(non_upper_case_globals)]','impl Card {','#[rustfmt::skip]',f'    pub const ALL: [Card; {len(all_ids)}] = ['+', '.join(f'Card({i})'for i in all_ids)+'];']
    lines.extend(f'    pub const {name}: Card = Card({index});'for name,index in metadata['constants'].items());lines.append('}')
    lines+=['#[rustfmt::skip]','pub const CREATURE_TYPES: &[&str] = &[',*[f'    {quote(t)},'for t in metadata['creature_types']],'];']
    for field,ty in metadata['helper_interface']:
        lines.append(f'pub(super) fn {field}(card: Card) -> {ty} {{ authored::RULES[card.index()].extras.{field} }}')
    coverage=[];sets=defaultdict(Counter)
    for c in (card for card in cards if card['category'] in ('physical', 'meld_face')):
        complete=records[c['index']]['complete'];row=dict(name=c['name'],standard_legal=c['standard_legal'],implemented=complete,implementation='typed_rust'if complete else None,definition=records[c['index']]['relative'],set=c['set'])
        coverage.append(row)
        if c['standard_legal']:
            sets[c['set']]['total']+=1;sets[c['set']]['complete'if complete else 'gated']+=1
    report=dict(schema=1,catalogue_version=version,standard_legal_cards=sum(c['standard_legal']for c in coverage),implemented_standard_cards=sum(c['standard_legal']and c['implemented']for c in coverage),implemented_total=sum(c['implemented']for c in coverage),token_definitions=len(metadata['tokens']),emblem_definitions=len(metadata['emblems']),adventure_definitions=sum(c['category']=='adventure'for c in cards),omen_definitions=sum(c['category']=='omen'for c in cards),definition_ownership={s:dict(v)for s,v in sorted(sets.items())},cards=coverage)
    outputs = workspace_catalogue.render(ROOT,metadata,records,version,definition_lines,'\n'.join(lines)+'\n',json.dumps(report,ensure_ascii=False,indent=2)+'\n')
    outputs[ROOT/'data/outside-card-names.tsv']=link_outside_names.render()
    outputs[ROOT/'data/artifact-card-names.txt'] = artifact_card_names.render(ROOT)
    outputs[ROOT/'data/creature-card-names.txt'] = artifact_card_names.render_kind(ROOT, 'Creature')
    return outputs

def main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('--check',action='store_true');args=p.parse_args()
    metadata,records,version=load();outputs=render(metadata,records,version)
    stale=[str(path.relative_to(ROOT))for path,value in outputs.items()if not path.is_file()or path.read_text(encoding='utf-8')!=value]
    if args.check and stale:raise SystemExit('stale metadata/module links: '+', '.join(stale))
    if not args.check:
        for path,value in outputs.items():
            path.parent.mkdir(parents=True,exist_ok=True)
            if not path.exists() or path.read_text(encoding='utf-8')!=value:path.write_text(value,encoding='utf-8',newline='\n')
    report=json.loads(outputs[ROOT/'data/standard/coverage.json']);print(json.dumps({k:v for k,v in report.items()if k not in ['cards','definition_ownership']}))
if __name__=='__main__':main()
