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

const REFLECT: CardRules = CardRules {
    effect: Effect::Spell(
        rustmage_core::cards::authored::one(TargetRule::Filtered {
            base: &TargetRule::Creature,
            predicate: &TargetPredicate::Nonlegendary,
        }),
        &[Instruction::NextEntryCohortCopiesTarget { kinds: 1 | 64 }],
    ),
    ..CardRules::EMPTY
};
const RETURN_OWN: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::ReturnOwnedGraveyardPermanentsOfKinds(
            1 | 2 | 64,
        )],
    ),
    ..CardRules::EMPTY
};
const RETURN_BOTH: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::ReturnGraveyardCreaturesToOwnersExceptRemembered],
    ),
    ..CardRules::EMPTY
};
fn register(g: &mut Game, model: CardId) -> u64 {
    let actor = g.actor().unwrap();
    let spell = put(g, actor, "Giant Growth", Zone::Hand);
    cast(g, spell, Some(Target::Card(model)));
    settle(g);
    let view = g.observe(actor);
    let effect = view.next_entry_copies.last().unwrap();
    assert_eq!(effect.model, g.object_ref(model));
    effect.effect
}
fn finish_cohort(g: &mut Game) {
    for _ in 0..64 {
        match &g.state.pending {
            Pending::EntryTimestamp { .. } => {
                choose(g, |a| matches!(a, Action::ChooseEntryTimestamp { .. }))
            }
            Pending::Priority if !g.state.stack.is_empty() || g.state.resolving.is_some() => {
                act(g, Action::Pass)
            }
            Pending::Priority => return,
            other => panic!("unexpected cohort decision {other:?}"),
        }
    }
    panic!("entry did not finish");
}

#[test]
fn the_next_whole_creature_and_planeswalker_event_copies_the_model_and_its_own_entry_counters() {
    let _rules = fixture_rules::activate(&[
        (Card::from_name("Giant Growth").unwrap(), &REFLECT),
        (Card::from_name("Divination").unwrap(), &RETURN_OWN),
        (Card::from_name("Savannah Lions").unwrap(), &COUNTERED_MODEL),
    ]);
    let p = Player::P0;
    let mut g = scenario(p);
    let model = put(&mut g, p.other(), "Savannah Lions", Zone::Battlefield);
    g.add_counter(model, CounterKind::PlusOne, 4);
    register(&mut g, model);
    let land = put(&mut g, p, "Forest", Zone::Hand);
    act(&mut g, Action::PlayLand { card: land });
    assert_eq!(g.observe(p).next_entry_copies.len(), 1);
    let bear = put(&mut g, p, "Grizzly Bears", Zone::Graveyard);
    let walker = put(&mut g, p, "Liliana of the Veil", Zone::Graveyard);
    let island = put(&mut g, p, "Island", Zone::Graveyard);
    let mass = put(&mut g, p, "Divination", Zone::Hand);
    cast(&mut g, mass, None);
    finish_cohort(&mut g);
    for entrant in [bear, walker] {
        let view = g.object_view(entrant);
        assert_eq!(
            (view.zone, view.card, view.controller),
            (
                Zone::Battlefield,
                Card::from_name("Savannah Lions").unwrap(),
                p
            )
        );
        assert_eq!((view.counters.plus_one, view.counters.loyalty), (1, 0));
        assert_eq!(stats(&g, entrant), (3, 2));
    }
    assert_eq!(g.object_view(island).card, Card::Island);
    assert!(g.observe(p).next_entry_copies.is_empty());
    let next = put(&mut g, p, "Hill Giant", Zone::Hand);
    cast(&mut g, next, None);
    settle(&mut g);
    assert_eq!(stats(&g, next), (3, 3));
}

#[test]
fn native_copy_indexes_other_entries_once_when_the_whole_graveyard_returns() {
    let _rules = fixture_rules::activate(&[
        (Card::from_name("Divination").unwrap(), &RETURN_BOTH),
        (Card::from_name("Grizzly Bears").unwrap(), &ORDINARY_COPY),
    ]);
    let p = Player::P0;
    let mut g = scenario(p);
    let model = put(&mut g, p.other(), "Savannah Lions", Zone::Battlefield);
    let bear = put(&mut g, p, "Grizzly Bears", Zone::Graveyard);
    let peers = (0..32)
        .map(|_| put(&mut g, p.other(), "Hill Giant", Zone::Graveyard))
        .collect::<Vec<_>>();
    let spell = put(&mut g, p, "Divination", Zone::Hand);
    cast(&mut g, spell, None);
    reach_copy(&mut g);
    let view = g.observe(p).entry_copy.unwrap();
    assert_eq!(view.entrant, g.object_ref(bear));
    assert_eq!(view.candidates, [g.object_ref(model)]);
    Game::take_relation_reads();
    let actions = g.legal_actions();
    let checks = Game::take_relation_reads();
    assert!(actions.contains(&Action::ChooseEntryCopy {
        object: Some(g.object_ref(model))
    }));
    assert!(
        checks <= 2 * g.state.objects.len(),
        "{checks} simultaneous entry comparisons"
    );
    let invalid = g.object_ref(peers[31]);
    reject(
        &mut g,
        Action::ChooseEntryCopy {
            object: Some(invalid),
        },
    );
    select_copy(&mut g, model);
    finish_cohort(&mut g);
    assert_eq!(
        g.object_view(bear).card,
        Card::from_name("Savannah Lions").unwrap()
    );
}

#[test]
fn successive_reflections_index_selected_effects_once_per_entrant() {
    let p = Player::P0;
    let mut g = scenario(p);
    let model = put(&mut g, p, "Savannah Lions", Zone::Battlefield);
    let model = g.object_ref(model);
    for _ in 0..48 {
        g.register_next_entry_copy(model, 1 | 64);
    }
    let ids = g
        .observe(p)
        .next_entry_copies
        .iter()
        .map(|row| row.effect)
        .collect::<Vec<_>>();
    let bear = put(&mut g, p, "Grizzly Bears", Zone::Hand);
    cast(&mut g, bear, None);
    reach_copy(&mut g);
    let choose = |effect| Action::ChooseNextEntryCopy { effect };
    for &id in ids.iter().step_by(2) {
        act(&mut g, choose(id));
    }
    let before = g.snapshot();
    let remaining = ids.iter().skip(1).step_by(2).copied().collect::<Vec<_>>();
    Game::take_relation_reads();
    let actions = g.legal_actions();
    let reads = Game::take_relation_reads();
    let offered = actions
        .iter()
        .filter_map(|a| match a {
            Action::ChooseNextEntryCopy { effect } => Some(*effect),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(offered, remaining);
    assert!(
        reads <= 6 * ids.len(),
        "{reads} membership checks for {} effects",
        ids.len()
    );
    Game::take_relation_reads();
    reject(&mut g, choose(ids[0]));
    assert!(Game::take_relation_reads() <= 6 * ids.len());
    let mut indexed = g.clone();
    let action = choose(remaining[0]);
    let index = actions.iter().position(|a| *a == action).unwrap();
    indexed.apply_index(p, indexed.revision(), index).unwrap();
    act(&mut g, action);
    assert_eq!(g.snapshot(), indexed.snapshot());
    g.restore(&before).unwrap();
    for &id in &remaining[..remaining.len() - 1] {
        act(&mut g, choose(id));
    }
    settle(&mut g);
    assert_eq!(
        g.object_view(bear).card,
        Card::from_name("Savannah Lions").unwrap()
    );
    assert!(g.observe(p).next_entry_copies.is_empty());
}

#[test]
fn each_affected_controller_orders_the_same_two_replacements_independently() {
    let _rules = fixture_rules::activate(&[
        (Card::from_name("Giant Growth").unwrap(), &REFLECT),
        (Card::from_name("Divination").unwrap(), &RETURN_BOTH),
    ]);
    let p = Player::P0;
    let mut g = scenario(p);
    let first_model = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let second_model = put(&mut g, p.other(), "Savannah Lions", Zone::Battlefield);
    let first = register(&mut g, first_model);
    let second = register(&mut g, second_model);
    let own = put(&mut g, p, "Grizzly Bears", Zone::Graveyard);
    let enemy = put(&mut g, p.other(), "Llanowar Elves", Zone::Graveyard);
    let spell = put(&mut g, p, "Divination", Zone::Hand);
    cast(&mut g, spell, None);
    reach_copy(&mut g);
    assert_eq!(g.actor(), Some(p));
    let view = g.observe(p).entry_copy.unwrap();
    assert_eq!(view.entrant, g.object_ref(own));
    assert_eq!(view.external, [first, second]);
    assert_eq!(view.active_definition, None);
    assert_eq!(view.origin, None);
    reject(&mut g, Action::ChooseEntryCopy { object: None });
    let checkpoint = g.snapshot();
    let mut branch = g.clone();
    let choice = Action::ChooseNextEntryCopy { effect: first };
    let index = branch
        .legal_actions()
        .iter()
        .position(|a| *a == choice)
        .unwrap();
    branch.apply_index(p, branch.revision(), index).unwrap();
    act(&mut g, choice);
    assert_eq!(g.snapshot(), branch.snapshot());
    assert_eq!(g.actor(), Some(p.other()));
    act(&mut g, Action::ChooseNextEntryCopy { effect: second });
    finish_cohort(&mut g);
    assert_eq!((stats(&g, own), stats(&g, enemy)), ((2, 1), (3, 3)));
    assert_eq!(g.object_view(enemy).controller, p.other());
    drop(g);
    branch.restore(&checkpoint).unwrap();
    act(&mut branch, Action::ChooseNextEntryCopy { effect: second });
    act(&mut branch, Action::ChooseNextEntryCopy { effect: first });
    finish_cohort(&mut branch);
    assert_eq!(
        (stats(&branch, own), stats(&branch, enemy)),
        ((3, 3), (2, 1))
    );
    assert!(branch.observe(p).next_entry_copies.is_empty());
}

#[test]
fn native_copy_and_reflection_compete_before_other_entry_replacements() {
    let _rules = fixture_rules::activate(&[
        (Card::from_name("Giant Growth").unwrap(), &REFLECT),
        (Card::from_name("Grizzly Bears").unwrap(), &ORDINARY_COPY),
        (Card::from_name("Savannah Lions").unwrap(), &COUNTERED_MODEL),
    ]);
    let p = Player::P0;
    let mut g = scenario(p);
    let model = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let other = put(&mut g, p, "Savannah Lions", Zone::Battlefield);
    let effect = register(&mut g, model);
    let clone = put(&mut g, p, "Grizzly Bears", Zone::Hand);
    cast(&mut g, clone, None);
    reach_copy(&mut g);
    let mut external_first = g.clone();
    select_copy(&mut g, other);
    settle(&mut g);
    act(&mut external_first, Action::ChooseNextEntryCopy { effect });
    settle(&mut external_first);
    for result in [&g, &external_first] {
        assert_eq!(
            result.object_view(clone).card,
            Card::from_name("Hill Giant").unwrap()
        );
        assert_eq!(result.object_view(clone).counters.plus_one, 0);
        assert_eq!(stats(result, clone), (3, 3));
    }
}

#[test]
fn changed_model_is_sampled_live_or_frozen_just_before_its_exact_departure() {
    let _rules = fixture_rules::activate(&[(Card::from_name("Giant Growth").unwrap(), &REFLECT)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let model = put(&mut g, p, "Savannah Lions", Zone::Battlefield);
    let desired = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    register(&mut g, model);
    let change = put(&mut g, p, "True Polymorph", Zone::Hand);
    announce(
        &mut g,
        change,
        &[Target::Card(model), Target::Card(desired)],
    );
    settle(&mut g);
    let mut bounced = g.clone();
    let bounce = put(&mut bounced, p, "Unsummon", Zone::Hand);
    cast(&mut bounced, bounce, Some(Target::Card(model)));
    settle(&mut bounced);
    assert_eq!(bounced.object_view(model).zone, Zone::Hand);
    assert_eq!(
        bounced.observe(p).next_entry_copies[0]
            .last_known
            .unwrap()
            .definition,
        Card::from_name("Hill Giant").unwrap()
    );
    for branch in [&mut g, &mut bounced] {
        let entrant = put(branch, p, "Llanowar Elves", Zone::Hand);
        cast(branch, entrant, None);
        settle(branch);
        assert_eq!(stats(branch, entrant), (3, 3));
        assert_eq!(
            branch.object_view(entrant).card,
            Card::from_name("Hill Giant").unwrap()
        );
    }
}

#[test]
fn an_unused_replacement_expires_at_cleanup() {
    let _scope = fixture_rules::activate(&[(Card::from_name("Giant Growth").unwrap(), &REFLECT)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let model = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let forest = put(&mut g, p.other(), "Forest", Zone::Battlefield);
    let other_forest = put(&mut g, p.other(), "Forest", Zone::Battlefield);
    register(&mut g, model);
    for _ in 0..80 {
        if g.state.active == p.other() && g.state.step == Step::Main1 {
            break;
        }
        match g.state.pending {
            Pending::Priority => act(&mut g, Action::Pass),
            _ => choose(&mut g, |a| matches!(a, Action::FinishAttackers)),
        }
    }
    assert_eq!((g.state.active, g.state.step), (p.other(), Step::Main1));
    assert!(g.observe(p).next_entry_copies.is_empty());
    act(&mut g, Action::TapMana { card: forest });
    act(&mut g, Action::TapMana { card: other_forest });
    let body = put(&mut g, p.other(), "Grizzly Bears", Zone::Hand);
    cast(&mut g, body, None);
    settle(&mut g);
    assert_eq!(stats(&g, body), (2, 2));
}

#[test]
fn a_linked_entry_must_settle_its_copy_order_before_casting() {
    const PRODUCER: CardRules = CardRules {
        effect: Effect::Creature(2, 1),
        activated: &[ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            cost: ActivationCost {
                sacrifice: true,
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::AddMana(ManaProduction::Fixed([
                1, 0, 0, 0, 0, 0,
            ]))],
            exhaust: false,
            cycling: false,
            sorcery: false,
            once_per_turn: false,
        }],
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[
        (Card::from_name("Giant Growth").unwrap(), &REFLECT),
        (Card::from_name("Savannah Lions").unwrap(), &PRODUCER),
        (Card::from_name("Llanowar Elves").unwrap(), &PRODUCER),
    ]);
    let p = Player::P0;
    let mut g = scenario(p);
    let producer = put(&mut g, p.other(), "Savannah Lions", Zone::Battlefield);
    let ordinary = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let good = register(&mut g, producer);
    let bad = register(&mut g, ordinary);
    let first = put(&mut g, p, "Llanowar Elves", Zone::Battlefield);
    let incoming = put(&mut g, p, "Grizzly Bears", Zone::Exile);
    g.state.exile_links.push(ExileLink {
        ability_origin: None,
        source: g.object_ref(first),
        exiled: g.object_ref(incoming),
        return_zone: Zone::Battlefield,
    });
    let spell = put(&mut g, p, "Pacifism", Zone::Hand);
    g.state.players[p.index()].mana = [0; 6];
    reject(&mut g, Action::AnnounceCast { card: spell });
    choose(
        &mut g,
        |a| matches!(a, Action::ActivateMana { card, ability: 0, .. } if *card == first),
    );
    assert!(matches!(g.state.pending, Pending::EntryCopy { .. }));
    let mut wrong = g.clone();
    act(&mut wrong, Action::ChooseNextEntryCopy { effect: good });
    reject(&mut wrong, Action::AnnounceCast { card: spell });
    act(&mut g, Action::ChooseNextEntryCopy { effect: bad });
    assert_eq!(
        g.object_view(incoming).card,
        Card::from_name("Savannah Lions").unwrap()
    );
    act(&mut g, Action::AnnounceCast { card: spell });
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(ordinary),
        },
    );
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(&mut g, Action::FinishTargets);
    }
    choose(
        &mut g,
        |a| matches!(a, Action::ActivateMana { card, ability: 0, .. } if *card == incoming),
    );
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(incoming).zone, Zone::Graveyard);
    assert_eq!(
        g.state.objects[spell as usize].attached_to,
        Some(g.object_ref(ordinary))
    );
}

#[test]
fn a_manifested_entry_masks_the_copy_until_it_turns_face_up() {
    const MANIFEST: CardRules = CardRules {
        effect: Effect::Spell(TargetPlan::NONE, &[Instruction::ManifestDread]),
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[
        (Card::from_name("Giant Growth").unwrap(), &REFLECT),
        (Card::from_name("Divination").unwrap(), &MANIFEST),
    ]);
    let p = Player::P0;
    let mut g = scenario(p);
    let model = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    register(&mut g, model);
    let physical = put(&mut g, p, "Grizzly Bears", Zone::Library);
    let cast_manifest = put(&mut g, p, "Divination", Zone::Hand);
    cast(&mut g, cast_manifest, None);
    for _ in 0..8 {
        if matches!(g.state.pending, Pending::Manifest { .. }) {
            break;
        }
        act(&mut g, Action::Pass);
    }
    assert!(matches!(g.state.pending, Pending::Manifest { .. }));
    let choice = g.object_ref(physical);
    act(&mut g, Action::ChooseManifest { object: choice });
    settle(&mut g);
    let face_down = g.object_ref(physical);
    assert!(g.is_face_down(face_down));
    assert_eq!(stats(&g, physical), (2, 2));
    let opposite = g.observe(p.other());
    assert!(
        !opposite
            .objects
            .iter()
            .any(|o| o.card == Card::from_name("Grizzly Bears").unwrap())
    );
    assert!(opposite.next_entry_copies.is_empty());
    // Inspect nested copy metadata as well as the visible face. The card
    // beneath the mask is still secret when a copy was chosen on entry.
    let masked = opposite
        .objects
        .iter()
        .find(|o| o.reference == face_down)
        .unwrap();
    assert!(
        masked
            .temporary_copy
            .as_ref()
            .is_none_or(|copy| copy.physical_card == masked.card)
    );
    assert!(
        opposite
            .face_down_permanents
            .iter()
            .any(|o| o.object == face_down && o.underlying.is_none())
    );
    assert!(
        g.observe(p)
            .face_down_permanents
            .iter()
            .any(|o| o.object == face_down && o.underlying == Some(Card::GrizzlyBears))
    );
    choose(
        &mut g,
        |a| matches!(a, Action::BeginFaceUp { object, .. } if *object == face_down),
    );
    choose(&mut g, |a| matches!(a, Action::PayFaceUp { .. }));
    settle(&mut g);
    assert!(!g.is_face_down(face_down));
    assert_eq!(
        g.object_view(physical).card,
        Card::from_name("Hill Giant").unwrap()
    );
    assert_eq!(stats(&g, physical), (3, 3));
}

#[test]
fn simultaneous_departures_and_phasing_freeze_the_model_before_its_supporting_copy_layer_ends() {
    let _scope = fixture_rules::activate(&[(Card::from_name("Giant Growth").unwrap(), &REFLECT)]);
    let p = Player::P0;
    let mut root = scenario(p);
    // Lower-ID grantor leaves first in the mass destruction.
    let grantor = put(&mut root, p.other(), "Llanowar Elves", Zone::Battlefield);
    let model = put(&mut root, p, "Savannah Lions", Zone::Battlefield);
    root.apply_temporary_copy(
        root.object_ref(model),
        CopyRecipe::new(Card::from_name("Hill Giant").unwrap()),
        CopyDeadline::WhileSource {
            source: root.object_ref(grantor),
        },
    );
    register(&mut root, model);
    for phase in [false, true] {
        let mut g = root.clone();
        if phase {
            let phase_out = put(&mut g, p, "Slip Out the Back", Zone::Hand);
            cast(&mut g, phase_out, Some(Target::Card(model)));
            settle(&mut g);
            assert_eq!(g.object_view(model).zone, Zone::PhasedOut);
        }
        let wrath = put(&mut g, p, "Day of Judgment", Zone::Hand);
        cast(&mut g, wrath, None);
        settle(&mut g);
        assert_eq!(g.object_view(grantor).zone, Zone::Graveyard);
        if phase {
            let mut returned = g.clone();
            returned.phase_in_for_untap(p);
            assert!(
                returned.observe(p).next_entry_copies[0]
                    .last_known
                    .is_none()
            );
            let entrant = put(&mut returned, p, "Grizzly Bears", Zone::Hand);
            cast(&mut returned, entrant, None);
            settle(&mut returned);
            assert_eq!(stats(&returned, entrant), (2, 1));
        } else {
            assert_eq!(g.object_view(model).zone, Zone::Graveyard);
        }
        let entrant = put(&mut g, p, "Grizzly Bears", Zone::Hand);
        cast(&mut g, entrant, None);
        settle(&mut g);
        assert_eq!(stats(&g, entrant), (3, 3));
        assert_eq!(g.object_view(entrant).counters.plus_one, 0);
    }
}
