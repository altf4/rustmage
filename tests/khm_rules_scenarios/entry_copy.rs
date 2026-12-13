//! Prospective copy effects use the entering object's controller, types, and exact donor.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::cards::*;
use rustmage_core::engine::ability_world::CharacteristicWorld;
use rustmage_core::engine::*;

const CONTROLLED: BattlefieldFilter = BattlefieldFilter {
    kinds: 0,
    relation: 0,
    nonland: false,
    tapped: None,
    without: Keywords::NONE,
    subtype: None,
    max_mana: u32::MAX,
};
const FROST_COPY: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    keywords: Keywords::CHANGELING,
    extras: &CardExtras {
        entry_copy: Some(EntryCopySpec {
            filters: &[CONTROLLED],
            optional: true,
        }),
        entry_copy_options: Some(&EntryCopyOptions {
            source: EntryCopySource::BattlefieldWithCreatureCopyBonus {
                keywords: Keywords::CHANGELING,
                plus_one_counters: 2,
            },
            exceptions: CopyExceptions {
                add_legendary: true,
                add_snow: true,
                ..CopyExceptions::NONE
            },
            ..EntryCopyOptions::DEFAULT
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const ORDINARY_COPY: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    keywords: Keywords::FLASH,
    extras: &CardExtras {
        entry_copy: Some(EntryCopySpec {
            filters: &[BattlefieldFilter {
                relation: -1,
                ..CONTROLLED
            }],
            optional: true,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const COUNTERED_MODEL: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    enters: InitialCounters {
        plus_one: 1,
        ..CardRules::EMPTY.enters
    },
    ..CardRules::EMPTY
};

fn reach_copy(g: &mut Game) {
    for _ in 0..12 {
        if matches!(g.state.pending, Pending::EntryCopy { .. }) {
            return;
        }
        assert_eq!(g.state.pending, Pending::Priority);
        act(g, Action::Pass);
    }
    panic!("entry-copy action expected");
}
fn select_copy(g: &mut Game, id: CardId) {
    let object = Some(g.object_ref(id));
    act(g, Action::ChooseEntryCopy { object });
}

#[test]
fn creature_entry_bonus_keeps_copiable_keywords_and_supertypes_but_not_its_extra_counters() {
    let _scope = fixture_rules::activate(&[
        (Card::from_name("Grizzly Bears").unwrap(), &FROST_COPY),
        (Card::from_name("Savannah Lions").unwrap(), &COUNTERED_MODEL),
        (Card::from_name("Llanowar Elves").unwrap(), &ORDINARY_COPY),
    ]);
    let p = Player::P0;
    let mut g = scenario(p);
    let model = put(&mut g, p, "Savannah Lions", Zone::Battlefield);
    let opposing = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let copy = put(&mut g, p, "Grizzly Bears", Zone::Hand);
    let second = put(&mut g, p.other(), "Llanowar Elves", Zone::Hand);
    cast(&mut g, copy, None);
    reach_copy(&mut g);
    let enemy = Some(g.object_ref(opposing));
    reject(&mut g, Action::ChooseEntryCopy { object: enemy });
    let saved = g.snapshot();
    let action = Action::ChooseEntryCopy {
        object: Some(g.object_ref(model)),
    };
    let index = g.legal_actions().iter().position(|a| *a == action).unwrap();
    let mut indexed = g.clone();
    indexed.apply_index(p, indexed.revision(), index).unwrap();
    act(&mut g, action);
    assert_eq!(indexed.snapshot(), g.snapshot());
    indexed.restore(&saved).unwrap();
    act(&mut indexed, Action::ChooseEntryCopy { object: None });
    settle(&mut indexed);
    assert_eq!(indexed.object_view(copy).zone, Zone::Graveyard);
    settle(&mut g);
    assert_eq!(stats(&g, copy), (5, 4));
    assert_eq!(g.object_view(copy).counters.plus_one, 3);
    assert!(g.legendary(copy) && g.snow(copy) && g.has_subtype(copy, "Dwarf"));
    assert!(!g.has_subtype(model, "Dwarf"));
    if g.actor() == Some(p) {
        act(&mut g, Action::Pass);
    }
    cast(&mut g, second, None);
    reach_copy(&mut g);
    select_copy(&mut g, copy);
    settle(&mut g);
    assert_eq!(g.object_view(second).counters.plus_one, 1);
    assert_eq!(stats(&g, second), (3, 2));
    assert!(g.legendary(second) && g.snow(second) && g.has_subtype(second, "Dwarf"));
}

#[test]
fn copying_an_animated_land_checks_the_entrant_for_counters_and_changeling() {
    let _scope =
        fixture_rules::activate(&[(Card::from_name("Grizzly Bears").unwrap(), &FROST_COPY)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let model = put(&mut g, p, "Mishra's Foundry", Zone::Battlefield);
    act(
        &mut g,
        Action::AnnounceActivate {
            card: model,
            ability: 1,
            counter_payment: Counters::default(),
        },
    );
    pay(&mut g);
    settle(&mut g);
    assert!(g.is_creature(model));
    let copy = put(&mut g, p, "Grizzly Bears", Zone::Hand);
    cast(&mut g, copy, None);
    reach_copy(&mut g);
    select_copy(&mut g, model);
    settle(&mut g);
    assert_eq!(g.current_kinds(copy), 2);
    assert!(g.legendary(copy) && g.snow(copy));
    assert!(!g.keywords(copy).contains(Keywords::CHANGELING));
    assert!(!g.has_subtype(copy, "Dwarf"));
    assert_eq!(g.object_view(copy).counters.plus_one, 0);
}
