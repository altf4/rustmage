//! Live recipient checks for attachments and effects that replace characteristics.
use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules, object, one};
use rustmage_core::engine::ability_world::CharacteristicWorld;
use rustmage_core::{cards::*, engine::*};

const CREATURE_AURA: AuraSpec = AuraSpec {
    kinds: 1,
    relation: -1,
    bonus: EquipmentSpec {
        stats: Stats {
            power: 0,
            toughness: 0,
        },
        keywords: Keywords::NONE,
    },
};
const GROUNDED: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::Filtered {
        base: &TargetRule::Creature,
        predicate: &TargetPredicate::WithoutKeyword(Keywords::FLYING),
    })),
    aura: Some(CREATURE_AURA),
    ..CardRules::EMPTY
};

#[test]
fn enchant_without_flying_restricts_untargeted_attachment_and_state_based_actions() {
    let aura = Card::from_name("Pacifism").unwrap();
    let _guard = fixture_rules::activate(&[(aura, &GROUNDED)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let host = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    let spell = spawn(&mut g, p, aura, Zone::Hand);
    cast(&mut g, spell, Some(Target::Card(host)));
    settle(&mut g);
    assert_eq!(g.object_view(spell).attached_to, Some(g.object_ref(host)));
    g.grant_keyword_effects(&[host], g.object_ref(host), Keywords::FLYING);
    g.state_based_actions();
    assert_eq!(g.object_view(spell).zone, Zone::Graveyard);
    assert!(!g.aura_can_enchant(aura, p, g.object_ref(host)));
}

const FORM: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(1 | 16)),
        &[Instruction::RemoveAbilitiesAndBecomeCreature {
            color: ChoiceColor::Green,
            creature_types: &["Elk"],
            base: (3, 3),
        }],
    ),
    ..CardRules::EMPTY
};
const FROG: CardRules = CardRules {
    effect: Effect::Aura(one(object(1))),
    aura: Some(CREATURE_AURA),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Type,
        fragments: &[
            StaticAbilityFragment::AttachedCharacteristics(&AttachedCharacteristics {
                name: None,
                form: PermanentForm::Creature,
                creature_types: &["Frog"],
                colors: &[ChoiceColor::Blue],
                base: Some((1, 1)),
            }),
            StaticAbilityFragment::RemoveAttachedAbilities,
        ],
    }],
    ..CardRules::EMPTY
};
#[test]
fn a_newer_aura_masks_the_resolved_form_until_detachment_and_blink_clears_both() {
    let aura = Card::from_name("Pacifism").unwrap();
    let _guard = fixture_rules::activate(&[(Card::Shock, &FORM), (aura, &FROG)]);
    let p = Player::P1;
    let mut g = scenario(p);
    let id = put(&mut g, p.other(), "Gingerbrute", Zone::Battlefield);
    g.add_counter(id, CounterKind::PlusOne, 1);
    assert!(g.has_subtype(id, "Food") && g.keywords(id).contains(Keywords::HASTE));
    let spell = spawn(&mut g, p, Card::Shock, Zone::Hand);
    cast(&mut g, spell, Some(Target::Card(id)));
    act(&mut g, Action::Pass);
    crate::eld::branch(&mut g, Action::Pass);
    settle(&mut g);
    assert_eq!(g.object_view(spell).zone, Zone::Graveyard);
    let check_elk = |g: &Game| {
        assert_eq!(g.current_kinds(id), 1);
        assert_eq!(g.colors(id), 16);
        assert_eq!(stats(g, id), (4, 4));
        assert!(g.has_subtype(id, "Elk"));
        assert!(!g.has_subtype(id, "Food") && !g.has_subtype(id, "Golem"));
        assert!(!g.printed_abilities_available(id));
        assert!(!g.keywords(id).contains(Keywords::HASTE));
    };
    check_elk(&g);
    let aura = spawn(&mut g, p, aura, Zone::Hand);
    cast(&mut g, aura, Some(Target::Card(id)));
    settle(&mut g);
    assert_eq!(g.colors(id), 2);
    assert_eq!(stats(&g, id), (2, 2));
    assert!(g.has_subtype(id, "Frog") && !g.has_subtype(id, "Elk"));
    g.grant_keyword_effects(&[id], g.object_ref(id), Keywords::FLYING);
    assert!(g.keywords(id).contains(Keywords::FLYING));
    g.move_object(aura, Zone::Graveyard);
    check_elk(&g);
    assert!(g.keywords(id).contains(Keywords::FLYING));
    g.expire_keyword_effects();
    assert!(!g.keywords(id).contains(Keywords::FLYING));
    check_elk(&g);
    g.move_object(id, Zone::Exile);
    g.move_object(id, Zone::Battlefield);
    assert_eq!(g.current_kinds(id), 1 | 16);
    assert_eq!(stats(&g, id), (1, 1));
    assert!(g.has_subtype(id, "Food") && g.keywords(id).contains(Keywords::HASTE));
    assert!(!g.has_subtype(id, "Elk"));
}

const BASE: LiveStaticEffect = LiveStaticEffect {
    recipients: LiveStatRecipients::CreaturesWithoutSubtype("Bear"),
    condition: None,
    power: Some(LiveStatValue::Fixed(3)),
    toughness: Some(LiveStatValue::Fixed(3)),
    bonus_power: 0,
    bonus_toughness: 0,
    keywords: Keywords::NONE,
    cannot_block_subtype: None,
};
const GLOBAL: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Base,
        fragments: &[StaticAbilityFragment::LiveBase(0, BASE)],
    }],
    extras: &CardExtras {
        live_static_effects: &[BASE],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

#[test]
fn subtype_exclusion_is_global_and_base_applies_before_counters() {
    let _guard = fixture_rules::activate(&[(Card::GrizzlyBears, &GLOBAL)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let own = spawn(&mut g, p, Card::GrizzlyBears, Zone::Battlefield);
    let enemy = spawn(&mut g, p.other(), Card::GrizzlyBears, Zone::Battlefield);
    let yours = put(&mut g, p, "Gingerbrute", Zone::Battlefield);
    let theirs = put(&mut g, p.other(), "Llanowar Elves", Zone::Battlefield);
    g.add_counter(theirs, CounterKind::PlusOne, 1);
    assert_eq!(stats(&g, own), (2, 2));
    assert_eq!(stats(&g, enemy), (2, 2));
    assert_eq!(stats(&g, yours), (3, 3));
    assert_eq!(stats(&g, theirs), (4, 4));
    g.move_object(own, Zone::Hand);
    assert_eq!(stats(&g, yours), (3, 3));
    g.move_object(enemy, Zone::Hand);
    assert_eq!(stats(&g, yours), (1, 1));
    assert_eq!(stats(&g, theirs), (2, 2));
}
