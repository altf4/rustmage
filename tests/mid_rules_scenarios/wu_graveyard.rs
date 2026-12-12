use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const FLASHBACK: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::GraveyardInstantSorceryFlashback,
            StaticAbilityFragment::SpellsCannotBeCountered,
        ],
    }],
    ..CardRules::EMPTY
};
const NONCREATURE: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::ControlledNoncreatureSpellsCannotBeCountered],
    }],
    ..CardRules::EMPTY
};

#[test]
fn spell_only_flashback_grants_use_proposed_faces_on_either_turn() {
    let provider = Card::from_name("Hill Giant").unwrap();
    let _rules = fixture_rules::activate(&[(provider, &FLASHBACK)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let source = spawn(&mut g, p, provider, Zone::Battlefield);
    let opt = put(&mut g, p, "Opt", Zone::Graveyard);
    let foreign = put(&mut g, p.other(), "Opt", Zone::Graveyard);
    let adventure = put(&mut g, p, "Picklock Prankster", Zone::Graveyard);
    let omen = put(&mut g, p, "Dirgur Island Dragon", Zone::Graveyard);
    g.state.active = p.other();
    let normal = |card| Action::AnnounceGrantedFlashback {
        card,
        flash_surcharge: false,
    };
    let face = |card, face| Action::AnnounceFaceFlashback {
        card,
        face,
        flash_surcharge: false,
    };
    reject(&mut g, normal(adventure));
    reject(&mut g, normal(foreign));
    assert!(g.legal_actions().contains(&normal(opt)));
    // Free the Fae is an instant; Skimming/GY timing comes from the selected Omen.
    let action = face(adventure, CastFace::Adventure);
    let snapshot = g.snapshot();
    let mut indexed = g.clone();
    let index = g.legal_actions().iter().position(|a| a == &action).unwrap();
    indexed.apply_index(p, indexed.revision(), index).unwrap();
    act(&mut g, action);
    assert_eq!(indexed.snapshot(), g.snapshot());
    indexed.restore(&snapshot).unwrap();
    indexed.move_object(source, Zone::Hand);
    reject(&mut indexed, face(adventure, CastFace::Adventure));
    pay(&mut g);
    let spell = g.state.stack.last().unwrap().clone();
    assert_eq!(spell.cast.unwrap().face, CastFace::Adventure);
    assert_eq!(spell.cast.unwrap().method, CastMethod::GrantedFlashback);
    assert!(!g.counter_stack_item(spell.id, false));
    g.move_object(source, Zone::Hand);
    assert!(g.counter_stack_item(spell.id, false));
    assert_eq!(g.object_view(adventure).zone, Zone::Exile);
    let mut own = scenario(p);
    spawn(&mut own, p, provider, Zone::Battlefield);
    let id = spawn(&mut own, p, indexed.object_view(omen).card, Zone::Graveyard);
    assert!(own.legal_actions().contains(&face(id, CastFace::Omen)));
}

#[test]
fn friendly_noncreature_protection_distinguishes_artifact_creatures_and_abilities() {
    let provider = Card::from_name("Hill Giant").unwrap();
    let _rules = fixture_rules::activate(&[(provider, &NONCREATURE)]);
    let p = Player::P0;
    let mut g = scenario(p);
    spawn(&mut g, p, provider, Zone::Battlefield);
    let opt = put(&mut g, p, "Opt", Zone::Hand);
    cast(&mut g, opt, None);
    let spell = g.state.stack.last().unwrap().clone();
    assert!(!g.stack_item_is_counterable(&spell));
    let mut opposing = spell.clone();
    opposing.controller = p.other();
    assert!(g.stack_item_is_counterable(&opposing));
    let mut ability = spell.clone();
    ability.kind = StackKind::ActivatedAbility { ability: 0 };
    assert!(g.stack_item_is_counterable(&ability));
    let mut other = scenario(p);
    spawn(&mut other, p, provider, Zone::Battlefield);
    let creature = put(&mut other, p, "Goldhound", Zone::Hand);
    cast(&mut other, creature, None);
    let spell = other.state.stack.last().unwrap().clone();
    assert!(other.counter_stack_item(spell.id, false));
    assert_eq!(other.object_view(creature).zone, Zone::Graveyard);
}

#[test]
fn a_disturbed_creature_is_a_targetless_back_face_spell_and_copies_as_a_transforming_token() {
    const COST: ManaCost = ManaCost {
        colored: [0, 1, 0, 0, 0, 0],
        generic: 1,
    };
    const FRONT: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        extras: &CardExtras {
            transforming_double_face: true,
            disturb_cost: Some(COST),
            ..CardExtras::EMPTY
        },
        ..CardRules::EMPTY
    };
    const BACK: CardRules = CardRules {
        effect: Effect::Creature(1, 2),
        keywords: Keywords::FLYING,
        extras: &CardExtras {
            zone_replacement: Some(ZoneReplacementRule::ExileSelfInsteadOfGraveyard),
            ..CardExtras::EMPTY
        },
        ..CardRules::EMPTY
    };
    let front = Card::GrizzlyBears;
    let back = Card::from_name("Goblin Piker").unwrap();
    let rules = fixture_rules::activate(&[(front, &FRONT), (back, &BACK)]);
    rules.pair_faces(front, back);
    let p = Player::P0;
    let mut g = scenario(p);
    let id = spawn(&mut g, p, front, Zone::Graveyard);
    let action = Action::AnnounceDisturb {
        object: g.object_ref(id),
        flash_surcharge: false,
    };
    act(&mut g, action);
    pay(&mut g);
    let spell = g.state.stack.last().unwrap().clone();
    assert!(spell.targets.is_empty());
    assert_eq!(spell.cast.unwrap().face, CastFace::Back);
    let mut counter = g.clone();
    assert!(counter.counter_stack_item(spell.id, false));
    assert_eq!(counter.object_view(id).zone, Zone::Exile);
    let copy = g.allocate_spell_copy(&spell, p);
    let token = copy.source.unwrap().id;
    g.state.stack.push(copy);
    settle(&mut g);
    for creature in [id, token] {
        assert_eq!(
            (g.object_view(creature).card, g.object_view(creature).zone),
            (back, Zone::Battlefield)
        );
        assert!(g.object_view(creature).keywords.contains(Keywords::FLYING));
    }
    assert!(g.state.objects[token as usize].is_token());
    g.move_object(id, Zone::Hand);
    assert_eq!(g.object_view(id).card, front);
}
