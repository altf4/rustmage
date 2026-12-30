//! Layer-six activation inheritance, exact ability instances and mana funding.

use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::cards::*;
use rustmage_core::engine::characteristic_layers::AnimationTypeMode;
use rustmage_core::engine::*;

const PLAYER: Player = Player::P0;
const ZERO: Mana = [0; 6];
const GREEN: Mana = [0, 0, 0, 0, 1, 0];
const WHITE: Mana = [1, 0, 0, 0, 0, 0];
const COUNTER: ActivatedAbility = ActivatedAbility {
    cost: ActivationCost::ZERO,
    guard: ActivationGuard::Always,
    origin: ActivationOrigin::Battlefield,
    targets: TargetPlan::NONE,
    program: &[Instruction::put_counters(
        Subject::Source,
        CounterKind::PlusOne,
        1,
    )],
    cycling: false,
    exhaust: false,
    sorcery: false,
    once_per_turn: true,
};
const MIMIC: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::InheritControlledCreatureActivations],
    }],
    ..CardRules::EMPTY
};
const DONOR: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[COUNTER],
    ..CardRules::EMPTY
};
const LINK_DONOR: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    extras: &CardExtras {
        borrows_exiled_activations: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const SELF_TEMPLATE: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[COUNTER],
    extras: &CardExtras {
        self_granted_activation_templates: &[0],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const AURA: CardRules = CardRules {
    effect: Effect::Aura(TargetPlan::Single(TargetSpec::one(TargetRule::CREATURE))),
    aura: Some(AuraSpec::CREATURE),
    ..CardRules::EMPTY
};
const AURA_ACTIVATIONS: CardRules = CardRules {
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::AttachmentActivation {
                ability: 0,
                tap_attachment: false,
            },
            StaticAbilityFragment::AttachmentTrigger(1),
        ],
    }],
    activated: &[COUNTER, COUNTER],
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::AttachedCreatureBecomesTapped,
            targets: TargetPlan::NONE,
            program: &[],
        },
        TriggeredAbility {
            condition: TriggerCondition::AttachedCreatureBecomesTapped,
            targets: TargetPlan::NONE,
            program: &[Instruction::gain_life(1)],
        },
    ],
    ..AURA
};
const AURA_MANA: CardRules = CardRules {
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::attached_mana(
            0,
            ManaProduction::Fixed(WHITE),
        )],
    }],
    ..AURA
};
const COPY_ABILITY: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::YOUR_ABILITY)),
        &[Instruction::COPY_TARGET_ABILITY],
    ),
    ..CardRules::EMPTY
};

fn named(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

fn inherited(game: &Game, source: CardId) -> Vec<InheritedAbilityView> {
    game.observe(PLAYER)
        .inherited_abilities
        .into_iter()
        .filter(|ability| ability.source == game.object_ref(source))
        .collect()
}

fn announcement(row: InheritedAbilityView) -> Action {
    Action::AnnounceInheritedAbility {
        source: row.source,
        slot: row.slot,
        counter_payment: Counters::default(),
    }
}

#[test]
fn temporary_copy_origins_use_one_index_per_world() {
    let mut game = scenario(PLAYER);
    let mut copies = Vec::new();
    for _ in 0..32 {
        let host = put(&mut game, PLAYER, "Grizzly Bears", Zone::Battlefield);
        let object = game.object_ref(host);
        game.apply_temporary_copy(
            object,
            CopyRecipe::new(Card::HillGiant),
            CopyDeadline::EndOfTurn,
        );
        copies.push((object, game.copy_ability_origin(object).unwrap()));
    }
    let before = game.snapshot();
    let inspect = |g: &Game| {
        Game::limit_next_legality_check(16 * copies.len());
        g.check_work(|| {
            ability_evaluation::during_visit(g, || {
                for &(object, origin) in &copies {
                    assert_eq!(g.copy_ability_origin(object), Some(origin));
                    assert_eq!(
                        ability_world::CharacteristicWorld::temporary_copy_view(g, object)
                            .unwrap()
                            .active_origin,
                        origin
                    );
                }
            })
        })
        .expect("one pass over the temporary copies");
    };
    inspect(&game);
    let (object, origin) = copies[31];
    game.apply_temporary_copy(
        object,
        CopyRecipe::new(Card::GoblinPiker),
        CopyDeadline::EndOfTurn,
    );
    ability_evaluation::during_visit(&game, || {
        let active = game.copy_ability_origin(object).unwrap();
        assert_ne!(active, origin);
        assert_eq!(
            ability_world::CharacteristicWorld::temporary_copy_view(&game, object)
                .unwrap()
                .active_origin,
            active
        );
    });
    game.restore(&before).unwrap();
    inspect(&game);
}

#[test]
fn live_names_controllers_and_exact_donors_gate_independent_source_use() {
    let mimic = named("Grizzly Bears");
    let donor_card = named("Hill Giant");
    let _rules = fixture_rules::activate(&[(mimic, &MIMIC), (donor_card, &DONOR)]);
    let mut game = scenario(PLAYER);
    let source = spawn(&mut game, PLAYER, mimic, Zone::Battlefield);
    let donor = spawn(&mut game, PLAYER, donor_card, Zone::Battlefield);
    spawn(&mut game, PLAYER.other(), donor_card, Zone::Battlefield);
    let renamed = spawn(&mut game, PLAYER, donor_card, Zone::Battlefield);
    let mut recipe = CopyRecipe::new(donor_card);
    recipe.overrides = Some(CopyOverrides {
        name: Some(mimic.name()),
        ..CopyOverrides::NONE
    });
    game.apply_temporary_copy(game.object_ref(renamed), recipe, CopyDeadline::EndOfTurn);
    let [row]: [InheritedAbilityView; 1] = inherited(&game, source).try_into().unwrap();
    assert_eq!(row.donor, game.object_ref(donor));

    let action = announcement(row);
    let mut stolen = game.clone();
    stolen.change_controller(row.donor, PLAYER.other());
    assert!(inherited(&stolen, source).is_empty());
    reject(&mut stolen, action.clone());
    let checkpoint = game.snapshot();
    let index = game
        .legal_actions()
        .iter()
        .position(|candidate| *candidate == action)
        .unwrap();
    let mut indexed = game.clone();
    indexed.apply_index(PLAYER, game.revision(), index).unwrap();
    act(&mut game, action.clone());
    assert_eq!(game.snapshot(), indexed.snapshot());
    indexed.restore(&checkpoint).unwrap();
    indexed
        .apply_index(PLAYER, indexed.revision(), index)
        .unwrap();
    assert_eq!(game.snapshot(), indexed.snapshot());
    pay(&mut game);
    reject(&mut game, action.clone());
    game.move_object(donor, Zone::Exile);
    assert!(inherited(&game, source).is_empty());
    settle(&mut game);
    assert_eq!(game.counter_count(source, CounterKind::PlusOne), 1);
    assert_eq!(game.counter_count(donor, CounterKind::PlusOne), 0);

    game.move_object(donor, Zone::Battlefield);
    let [fresh]: [InheritedAbilityView; 1] = inherited(&game, source).try_into().unwrap();
    assert_ne!(fresh.donor, row.donor);
    assert_ne!(fresh.slot, row.slot);
    reject(&mut game, action);
    act(&mut game, announcement(fresh));
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.counter_count(source, CounterKind::PlusOne), 2);
}

#[test]
fn an_older_inheritor_depends_on_a_later_activation_grant_and_ability_loss() {
    let mimic = named("Grizzly Bears");
    let aura_card = named("Ringing Strike Mastery");
    let _rules = fixture_rules::activate(&[(mimic, &MIMIC), (aura_card, &AURA_ACTIVATIONS)]);
    let mut game = scenario(PLAYER);
    let source = spawn(&mut game, PLAYER, mimic, Zone::Battlefield);
    let donor = put(&mut game, PLAYER, "Hill Giant", Zone::Battlefield);
    let aura = spawn(&mut game, PLAYER, aura_card, Zone::Battlefield);
    game.state.objects[aura as usize].attached_to = Some(game.object_ref(donor));

    let [row]: [InheritedAbilityView; 1] = inherited(&game, source).try_into().unwrap();
    assert_eq!(
        (row.donor, row.definition, row.ability),
        (game.object_ref(donor), aura_card, 0)
    );
    let mut blanked_donor = game.clone();
    let donor_ref = blanked_donor.object_ref(donor);
    blanked_donor.remove_abilities_exact(
        &[donor_ref],
        donor_ref,
        PLAYER,
        AnimationDuration::Permanent,
    );
    assert!(inherited(&blanked_donor, source).is_empty());
    reject(&mut blanked_donor, announcement(row));
    let mut blanked_source = game.clone();
    blanked_source.remove_abilities_exact(
        &[row.source],
        row.source,
        PLAYER,
        AnimationDuration::Permanent,
    );
    assert!(inherited(&blanked_source, source).is_empty());
    reject(&mut blanked_source, announcement(row));

    act(&mut game, announcement(row));
    pay(&mut game);
    game.move_object(aura, Zone::Exile);
    settle(&mut game);
    assert_eq!(game.counter_count(source, CounterKind::PlusOne), 1);
    assert_eq!(game.counter_count(donor, CounterKind::PlusOne), 0);
}

#[test]
fn differently_named_inheritors_break_dependency_loops_in_timestamp_order() {
    let first = named("Grizzly Bears");
    let second = named("Bear Cub");
    let donor = named("Hill Giant");
    let _rules = fixture_rules::activate(&[(first, &MIMIC), (second, &MIMIC), (donor, &DONOR)]);
    let mut game = scenario(PLAYER);
    let older = spawn(&mut game, PLAYER, first, Zone::Battlefield);
    let newer = spawn(&mut game, PLAYER, second, Zone::Battlefield);
    let donor = spawn(&mut game, PLAYER, donor, Zone::Battlefield);
    let older_rows = inherited(&game, older);
    let newer_rows = inherited(&game, newer);
    assert_eq!(older_rows.len(), 1);
    assert_eq!(older_rows[0].donor, game.object_ref(donor));
    assert_eq!(newer_rows.len(), 2);
    assert!(
        newer_rows
            .iter()
            .any(|row| row.donor == game.object_ref(older))
    );
    assert!(
        newer_rows
            .iter()
            .any(|row| row.donor == game.object_ref(donor))
    );
    assert_ne!(newer_rows[0].slot, newer_rows[1].slot);
    for row in newer_rows {
        let action = announcement(row);
        act(&mut game, action.clone());
        pay(&mut game);
        settle(&mut game);
        reject(&mut game, action);
    }
    assert_eq!(game.counter_count(newer, CounterKind::PlusOne), 2);
    assert_eq!(game.counter_count(older, CounterKind::PlusOne), 0);
    assert_eq!(game.counter_count(donor, CounterKind::PlusOne), 0);
}

#[test]
fn copy_retained_self_granted_and_linked_activations_are_each_inherited() {
    let mimic = named("Grizzly Bears");
    let printed = named("Hill Giant");
    let link_donor = named("Bear Cub");
    let self_template = named("Fountainport Bell");
    let _rules = fixture_rules::activate(&[
        (mimic, &MIMIC),
        (
            printed,
            &CardRules {
                activated: &[ActivatedAbility {
                    once_per_turn: false,
                    ..COUNTER
                }],
                ..DONOR
            },
        ),
        (link_donor, &LINK_DONOR),
        (self_template, &SELF_TEMPLATE),
    ]);
    let mut game = scenario(PLAYER);
    let source = spawn(&mut game, PLAYER, mimic, Zone::Battlefield);
    let donor = spawn(&mut game, PLAYER, link_donor, Zone::Battlefield);
    let copier = put(&mut game, PLAYER, "Healer's Hawk", Zone::Battlefield);
    let exiled = spawn(&mut game, PLAYER.other(), printed, Zone::Exile);
    let mut recipe = CopyRecipe::new(named("Healer's Hawk"));
    recipe.exceptions.retained_activation = Some(RetainedCopyActivation {
        definition: printed,
        ability: 0,
    });
    game.apply_temporary_copy(game.object_ref(copier), recipe, CopyDeadline::EndOfTurn);
    let packet = game.activation_packet(PLAYER, donor, 0);
    game.remember_borrowed_exile(&packet, game.object_ref(exiled), false);
    let time = game.next_role_timestamp();
    game.grant_recipient_ability(
        game.object_ref(donor),
        self_template,
        SelfGrantedAbilityKind::Activated { ability: 0 },
        time,
        None,
    );
    let rows = inherited(&game, source);
    assert_eq!(rows.len(), 3);
    assert!(
        rows.iter()
            .any(|row| row.donor == game.object_ref(copier) && row.definition == printed)
    );
    assert!(
        rows.iter()
            .any(|row| row.donor == game.object_ref(donor) && row.definition == printed)
    );
    assert!(
        rows.iter()
            .any(|row| row.donor == game.object_ref(donor) && row.definition == self_template)
    );
    for row in rows {
        act(&mut game, announcement(row));
        pay(&mut game);
        settle(&mut game);
    }
    assert_eq!(game.counter_count(source, CounterKind::PlusOne), 3);
    game.move_object(exiled, Zone::Hand);
    assert_eq!(inherited(&game, source).len(), 2);
}

#[test]
fn equipment_grants_keep_exact_equipment_costs_and_use_the_inheritors_tap() {
    let mimic = named("Grizzly Bears");
    let _rules = fixture_rules::activate(&[(mimic, &MIMIC)]);
    let mut game = scenario(PLAYER);
    let source = spawn(&mut game, PLAYER, mimic, Zone::Battlefield);
    let donor = put(&mut game, PLAYER, "Hill Giant", Zone::Battlefield);
    let hammer = put(
        &mut game,
        PLAYER,
        "Deconstruction Hammer",
        Zone::Battlefield,
    );
    let victim = put(
        &mut game,
        PLAYER.other(),
        "Fountainport Bell",
        Zone::Battlefield,
    );
    assert!(game.attach_equipment(game.object_ref(hammer), game.object_ref(donor)));
    let [row]: [InheritedAbilityView; 1] = inherited(&game, source).try_into().unwrap();
    assert_eq!(row.donor, game.object_ref(donor));
    act(&mut game, announcement(row));
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(victim),
        },
    );
    pay(&mut game);
    assert!(game.object_view(source).tapped);
    assert!(!game.object_view(donor).tapped);
    assert_eq!(game.object_view(hammer).zone, Zone::Graveyard);
    assert!(inherited(&game, source).is_empty());
    settle(&mut game);
    assert_eq!(game.object_view(victim).zone, Zone::Graveyard);
}

#[test]
fn inherited_land_and_attachment_mana_use_the_inheritor_before_the_cast() {
    let mimic = named("Grizzly Bears");
    let aura_card = named("Ringing Strike Mastery");
    let _rules = fixture_rules::activate(&[(mimic, &MIMIC), (aura_card, &AURA_MANA)]);
    let mut parent = scenario(PLAYER);
    let source = spawn(&mut parent, PLAYER, mimic, Zone::Battlefield);
    let creature = put(&mut parent, PLAYER, "Hill Giant", Zone::Battlefield);
    let aura = spawn(&mut parent, PLAYER, aura_card, Zone::Battlefield);
    parent.state.objects[aura as usize].attached_to = Some(parent.object_ref(creature));
    let forest = put(&mut parent, PLAYER, "Forest", Zone::Battlefield);
    parent.change_object_form(
        parent.object_ref(forest),
        AnimationSpec {
            artifact: false,
            creature_types: AnimationCreatureTypes::Unchanged,
            base: Some((2, 2)),
            keywords: Keywords::NONE,
            duration: AnimationDuration::EndOfTurn,
        },
        AnimationTypeMode::AddCreature,
    );
    for donor in [creature, forest] {
        parent.state.objects[donor as usize].tapped = true;
    }
    parent.state.players[PLAYER.index()].mana = ZERO;
    let rows = inherited(&parent, source);
    assert_eq!(rows.len(), 2);
    for (donor, production, spell, target) in [
        (forest, GREEN, "Giant Growth", Some(Target::Card(source))),
        (creature, WHITE, "Healer's Hawk", None),
    ] {
        let row = rows.iter().find(|row| row.donor.card == donor).unwrap();
        let mut game = parent.clone();
        let spell = put(&mut game, PLAYER, spell, Zone::Hand);
        let action = Action::AnnounceCast { card: spell };
        let mut absent = game.clone();
        absent.move_object(donor, Zone::Exile);
        reject(&mut absent, action.clone());
        reject(&mut game, action.clone());
        let mana = Action::AnnounceInheritedMana {
            source: row.source,
            slot: row.slot,
            counter_payment: Counters::default(),
            production,
        };
        act(&mut game, mana.clone());
        pay(&mut game);
        assert!(game.object_view(source).tapped);
        assert_eq!(game.state.players[PLAYER.index()].mana, production);
        reject(&mut game, mana);
        act(&mut game, action);
        if let Some(target) = target {
            act(&mut game, Action::ChooseTarget { target });
        }
        pay(&mut game);
        settle(&mut game);
        assert_eq!(game.state.players[PLAYER.index()].mana, ZERO);
        if target.is_some() {
            assert_eq!(stats(&game, source), (5, 5));
        } else {
            assert_eq!(game.object_view(spell).zone, Zone::Battlefield);
        }
    }
}

fn animated_vacuum(game: &mut Game) -> CardId {
    let vacuum = put(game, PLAYER, "Ghost Vacuum", Zone::Battlefield);
    game.change_object_form(
        game.object_ref(vacuum),
        AnimationSpec {
            artifact: false,
            creature_types: AnimationCreatureTypes::Unchanged,
            base: Some((2, 2)),
            keywords: Keywords::NONE,
            duration: AnimationDuration::EndOfTurn,
        },
        AnimationTypeMode::AddCreature,
    );
    vacuum
}

#[test]
fn inherited_slot_and_link_checks_use_the_same_allowance() {
    let mimic = named("Grizzly Bears");
    let _rules = fixture_rules::activate(&[(mimic, &MIMIC)]);
    let mut game = scenario(PLAYER);
    let recipient = spawn(&mut game, PLAYER, mimic, Zone::Battlefield);
    for _ in 0..8 {
        animated_vacuum(&mut game);
    }
    let abilities = inherited_activations::abilities(&game, recipient);
    assert_eq!(abilities.len(), 16);
    let rows = abilities.iter().map(|a| a.slot_row()).collect::<Vec<_>>();
    let lookup = || {
        let mut slot = abilities[15];
        slot.slot = 0;
        borrowed_activations::assign_slot(&game, &mut rows.clone(), &mut slot);
        slot.slot
    };
    let pair = || {
        let mut granted = abilities.clone();
        for a in &mut granted {
            a.link = None;
        }
        borrowed_activations::assign_inherited_links(&mut rows.clone(), &mut granted);
        granted
    };
    let before = game.snapshot();
    Game::limit_next_legality_check(0);
    let lookup_stopped = game.check_work(lookup).is_none();
    Game::limit_next_legality_check(0);
    let pairing_stopped = game.check_work(pair).is_none();
    assert!(
        lookup_stopped && pairing_stopped,
        "slot stopped {lookup_stopped}, pairing stopped {pairing_stopped}"
    );
    assert_eq!(game.check_work(lookup), Some(abilities[15].slot));
    assert_eq!(game.check_work(pair), Some(abilities));
    assert_eq!(game.snapshot(), before);
}

// The linked cards are real activations before layer six, even if an
// earlier effect removes them all before the later effect is examined.
fn linked_crawler(game: &mut Game, n: usize) -> CardId {
    let crawler = put(game, PLAYER, "Patchwork Crawler", Zone::Battlefield);
    let packet = game.activation_packet(PLAYER, crawler, 0);
    for _ in 0..n {
        let donor = put(game, PLAYER, "Unholy Officiant", Zone::Exile);
        game.remember_borrowed_exile(&packet, game.object_ref(donor), false);
    }
    game.add_counter(crawler, CounterKind::PlusOne, n as u64);
    crawler
}

fn critical_hits(game: &mut Game, id: CardId, count: usize) {
    let spell = put(game, PLAYER, "Critical Hit", Zone::Graveyard);
    for _ in 0..count {
        game.grant_keyword_abilities(&[id], game.object_ref(spell), Keywords::DOUBLE_STRIKE);
    }
}

#[test]
fn a_rejected_inherited_activation_indexes_inactive_links_once() {
    let mut costs = Vec::new();
    for hits in [4usize, 8] {
        let n = hits.pow(3);
        let mut game = scenario(PLAYER);
        let crawler = linked_crawler(&mut game, n);
        let blank = put(&mut game, PLAYER, "Witness Protection", Zone::Battlefield);
        game.state.objects[blank as usize].attached_to = Some(game.object_ref(crawler));
        critical_hits(&mut game, crawler, hits);
        let later = put(&mut game, PLAYER, "Frogify", Zone::Battlefield);
        game.state.objects[later as usize].attached_to = Some(game.object_ref(crawler));
        let mimic = put(
            &mut game,
            PLAYER,
            "Marvin, Murderous Mimic",
            Zone::Battlefield,
        );
        let suppressed = Action::AnnounceInheritedAbility {
            source: game.object_ref(mimic),
            // No inherited instance remains for this recipient.
            slot: u64::MAX,
            counter_payment: Counters::default(),
        };
        let before = game.snapshot();
        Game::take_relation_reads();
        let legal = game.check_work(|| {
            game.visit_requested_actions(Some(&suppressed), |action| action == suppressed)
        });
        let reads = Game::take_relation_reads();
        assert_eq!(
            legal,
            Some(false),
            "must reject without exhausting the limit"
        );
        costs.push((n, hits, reads));
        assert!(inherited(&game, mimic).is_empty());
        reject(&mut game, suppressed);
        assert_eq!(game.snapshot(), before);
    }
    assert!(
        costs
            .iter()
            .all(|&(n, _, reads)| (n..=3 * n + 8).contains(&reads)),
        "links, other effects, rows read: {costs:?}"
    );
}

#[test]
fn a_linked_grant_checks_only_its_own_exiles_during_inheritance() {
    let mut game = scenario(PLAYER);
    let n = 32;
    let crawler = linked_crawler(&mut game, n);
    critical_hits(&mut game, crawler, 12);
    let cauldron = put(
        &mut game,
        PLAYER,
        "Agatha's Soul Cauldron",
        Zone::Battlefield,
    );
    let mimic = put(
        &mut game,
        PLAYER,
        "Marvin, Murderous Mimic",
        Zone::Battlefield,
    );
    Game::take_relation_reads();
    let rows = game
        .check_work(|| {
            ability_evaluation::during_visit(&game, || {
                inherited_activations::abilities(&game, mimic)
            })
        })
        .unwrap();
    let reads = Game::take_relation_reads();
    assert_eq!(rows.len(), n + 1);
    assert_eq!(
        rows.iter()
            .filter(|row| row.definition == named("Unholy Officiant"))
            .count(),
        n
    );
    assert!(
        (n..=3 * n + 8).contains(&reads),
        "{reads} borrowed rows for {n} links and an empty Cauldron"
    );

    let elf = put(&mut game, PLAYER, "Llanowar Elves", Zone::Exile);
    let packet = game.activation_packet(PLAYER, cauldron, 0);
    game.remember_borrowed_exile(&packet, game.object_ref(elf), true);
    let now = inherited(&game, mimic);
    assert_eq!(now.len(), n + 2);
    let mana = now
        .iter()
        .find(|a| a.definition == named("Llanowar Elves"))
        .unwrap();
    assert_eq!(mana.donor, game.object_ref(crawler));
    let action = Action::AnnounceInheritedMana {
        source: mana.source,
        slot: mana.slot,
        counter_payment: Counters::default(),
        production: GREEN,
    };
    let index = game
        .legal_actions()
        .iter()
        .position(|a| *a == action)
        .unwrap();
    let before = game.snapshot();
    let mut indexed = game.clone();
    indexed.apply_index(PLAYER, game.revision(), index).unwrap();
    act(&mut game, action.clone());
    assert_eq!(game.snapshot(), indexed.snapshot());
    game.restore(&before).unwrap();
    game.move_object(elf, Zone::Graveyard);
    reject(&mut game, action);
    assert_eq!(inherited(&game, mimic).len(), n + 1);
}

#[test]
fn a_saved_layer_still_charges_for_repeated_inherited_reads() {
    let mut game = scenario(PLAYER);
    linked_crawler(&mut game, 16);
    let mimic = put(
        &mut game,
        PLAYER,
        "Marvin, Murderous Mimic",
        Zone::Battlefield,
    );
    let view = ability_evaluation::evaluate_inherited(&game);
    let abilities = &view.result.objects[mimic as usize].inherited;
    assert_eq!(abilities.len(), 17);
    let copy = || abilities.clone();
    Game::limit_next_legality_check(abilities.len() - 1);
    assert!(
        game.check_work(copy).is_none(),
        "an unmetered clone bypasses the shared allowance"
    );
    Game::limit_next_legality_check(abilities.len());
    assert_eq!(game.check_work(copy).as_ref(), Some(abilities));
}

#[test]
fn acquired_ability_checks_index_recipient_and_time_after_ability_loss() {
    let template = named("Fountainport Bell");
    let _rules = fixture_rules::activate(&[(template, &SELF_TEMPLATE)]);
    let mut game = scenario(PLAYER);
    let first = put(&mut game, PLAYER, "Grizzly Bears", Zone::Battlefield);
    let second = put(&mut game, PLAYER, "Hill Giant", Zone::Battlefield);
    let first_ref = game.object_ref(first);
    let second_ref = game.object_ref(second);
    let kind = SelfGrantedAbilityKind::Activated { ability: 0 };
    let shared = game.next_role_timestamp();
    for recipient in [first_ref, second_ref] {
        game.grant_recipient_ability(recipient, template, kind, shared, None);
    }
    // Only the second creature loses the shared instance. The later
    // instances on that creature survive even while the Aura is attached.
    let aura = put(&mut game, PLAYER, "Witness Protection", Zone::Battlefield);
    game.state.objects[aura as usize].attached_to = Some(second_ref);
    let mut times = Vec::new();
    for _ in 0..32 {
        let time = game.next_role_timestamp();
        game.grant_recipient_ability(second_ref, template, kind, time, None);
        times.push(time);
    }
    let saved = game.snapshot();
    let query = game.characteristic_query();
    assert!(query.self_grant_available(first_ref, shared));
    assert!(!query.self_grant_available(second_ref, shared));
    assert!(!query.self_grant_available(first_ref, times[0]));
    Game::limit_next_legality_check(8 * times.len());
    assert_eq!(
        game.check_work(|| times
            .iter()
            .all(|&t| query.self_grant_available(second_ref, t))),
        Some(true)
    );
    game.move_object(aura, Zone::Graveyard);
    assert!(
        game.characteristic_query()
            .self_grant_available(second_ref, shared)
    );
    game.restore(&saved).unwrap();
    assert!(
        !game
            .characteristic_query()
            .self_grant_available(second_ref, shared)
    );
    game.move_object(second, Zone::Graveyard);
    assert!(
        !game
            .characteristic_query()
            .self_grant_available(second_ref, times[0])
    );
}

fn inherited_link_action(game: &Game, source: CardId, donor: CardId, ability: u16) -> Action {
    announcement(
        inherited(game, source)
            .into_iter()
            .find(|row| row.donor == game.object_ref(donor) && row.ability == ability)
            .unwrap(),
    )
}

fn mimic_and_animated_buggy() -> (Game, CardId, CardId, Action) {
    let mut game = scenario(PLAYER);
    let mimic = put(
        &mut game,
        PLAYER,
        "Marvin, Murderous Mimic",
        Zone::Battlefield,
    );
    let buggy = put(&mut game, PLAYER, "Rocketeer Boostbuggy", Zone::Battlefield);
    game.state.players[0].mana = ZERO;
    let printed = Action::AnnounceActivate {
        card: buggy,
        ability: 1,
        counter_payment: Counters::default(),
    };
    act(&mut game, printed.clone());
    let pilot = game.object_ref(mimic);
    act(&mut game, Action::ChooseCrewer { object: pilot });
    act(&mut game, Action::FinishCrew);
    settle(&mut game);
    assert!(game.is_creature(buggy));

    (game, mimic, buggy, printed)
}

#[test]
fn inherited_crew_requires_an_untapped_pilot_other_than_the_mimic() {
    let (mut game, mimic, buggy, printed) = mimic_and_animated_buggy();
    // The animated vehicle can crew Marvin, but cannot crew itself.
    reject(&mut game, printed.clone());
    let copied = inherited_link_action(&game, mimic, buggy, 1);
    let index = game
        .legal_actions()
        .iter()
        .position(|a| a == &copied)
        .unwrap();
    game.apply_index(PLAYER, game.revision(), index).unwrap();
    let helper = game.object_ref(buggy);
    act(&mut game, Action::ChooseCrewer { object: helper });
    act(&mut game, Action::FinishCrew);
    assert!(game.object_view(buggy).tapped);
    assert!(!game.legal_actions().contains(&copied));
    reject(&mut game, copied.clone());

    put(&mut game, PLAYER, "Bear Cub", Zone::Battlefield);
    let menu = game.legal_actions();
    assert!(menu.contains(&printed));
    assert!(menu.contains(&copied));
}

fn mimic_and_tapped_beaver() -> (Game, CardId, CardId, Action) {
    let mut game = scenario(PLAYER);
    let mimic = put(
        &mut game,
        PLAYER,
        "Marvin, Murderous Mimic",
        Zone::Battlefield,
    );
    let beaver = put(&mut game, PLAYER, "Giant Beaver", Zone::Battlefield);
    let copied = inherited_link_action(&game, mimic, beaver, 0);
    act(&mut game, copied.clone());
    let donor = game.object_ref(beaver);
    act(&mut game, Action::ChooseSaddler { object: donor });
    act(&mut game, Action::FinishSaddle);
    settle(&mut game);
    assert!(game.object_view(beaver).tapped);

    (game, mimic, beaver, copied)
}

#[test]
fn inherited_saddle_requires_enough_combined_power_without_the_mimic() {
    let (mut game, _, _, copied) = mimic_and_tapped_beaver();
    // The two-power Cub alone is short of saddle 3, even with Marvin untapped.
    let bear = put(&mut game, PLAYER, "Bear Cub", Zone::Battlefield);
    assert!(!game.legal_actions().contains(&copied));
    reject(&mut game, copied.clone());
    let elf = put(&mut game, PLAYER, "Llanowar Elves", Zone::Battlefield);
    assert!(game.legal_actions().contains(&copied));
    act(&mut game, copied);
    for id in [bear, elf] {
        let object = game.object_ref(id);
        act(&mut game, Action::ChooseSaddler { object });
    }
    act(&mut game, Action::FinishSaddle);
    settle(&mut game);
    assert!(game.object_view(bear).tapped && game.object_view(elf).tapped);
}

#[test]
fn inherited_saddle_only_uses_interface_aces_toughness_for_a_mount() {
    let (mut game, mimic, beaver, copied) = mimic_and_tapped_beaver();
    let ace = put(&mut game, PLAYER, "Interface Ace", Zone::Battlefield);
    let object = game.object_ref(ace);
    assert!(!game.legal_actions().contains(&copied));
    reject(&mut game, copied.clone());

    // The tapped Beaver is still a Mount. The Ace can saddle it alone.
    act(
        &mut game,
        Action::AnnounceActivate {
            card: beaver,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    act(&mut game, Action::ChooseSaddler { object });
    act(&mut game, Action::FinishSaddle);
    settle(&mut game);
    assert!(game.is_saddled(game.object_ref(beaver)));
    assert!(!game.object_view(ace).tapped);

    put(&mut game, PLAYER, "Maskwood Nexus", Zone::Battlefield);
    assert!(game.has_subtype(mimic, "Mount"));
    assert!(game.legal_actions().contains(&copied));
    act(&mut game, copied);
    act(&mut game, Action::ChooseSaddler { object });
    act(&mut game, Action::FinishSaddle);
    settle(&mut game);
    assert!(game.object_view(ace).tapped);
}

#[test]
fn inherited_saddle_gives_the_vaulter_trigger_only_for_an_actual_mount() {
    for mount in [false, true] {
        let mut game = scenario(PLAYER);
        let mimic = put(
            &mut game,
            PLAYER,
            "Marvin, Murderous Mimic",
            Zone::Battlefield,
        );
        let donor = put(&mut game, PLAYER, "Giant Beaver", Zone::Battlefield);
        let rider = put(&mut game, PLAYER, "Canyon Vaulter", Zone::Battlefield);
        if mount {
            put(&mut game, PLAYER, "Maskwood Nexus", Zone::Battlefield);
        }
        let action = inherited_link_action(&game, mimic, donor, 0);
        act(&mut game, action);
        let object = game.object_ref(rider);
        act(&mut game, Action::ChooseSaddler { object });
        act(&mut game, Action::FinishSaddle);
        assert!(game.object_view(rider).tapped);
        assert_eq!(game.saddle_contributors(game.object_ref(mimic)), &[object]);
        assert_eq!(game.state.stack.len(), if mount { 2 } else { 1 });
        settle(&mut game);
        assert!(game.is_saddled(game.object_ref(mimic)));
        assert_eq!(game.keywords(mimic).contains(Keywords::FLYING), mount);
    }
}

#[test]
fn inherited_crew_of_a_mount_does_not_trigger_vehicle_bonuses() {
    let (mut game, mimic, buggy, printed) = mimic_and_animated_buggy();
    put(&mut game, PLAYER, "Maskwood Nexus", Zone::Battlefield);
    assert!(game.has_subtype(mimic, "Mount"));
    assert!(!game.has_subtype(mimic, "Vehicle"));
    let copied = inherited_link_action(&game, mimic, buggy, 1);
    for (action, recipient, vehicle) in [(copied, mimic, false), (printed, buggy, true)] {
        let pilot = put(&mut game, PLAYER, "Reckless Velocitaur", Zone::Battlefield);
        let object = game.object_ref(pilot);
        let power = stats(&game, recipient).0;
        act(&mut game, action);
        act(&mut game, Action::ChooseCrewer { object });
        act(&mut game, Action::FinishCrew);
        assert!(game.object_view(pilot).tapped);
        assert_eq!(game.state.stack.len(), if vehicle { 2 } else { 1 });
        settle(&mut game);
        assert_eq!(
            game.keywords(recipient).contains(Keywords::TRAMPLE),
            vehicle
        );
        assert_eq!(
            stats(&game, recipient).0,
            power + if vehicle { 2 } else { 0 }
        );
    }
}

fn queue_inherited_exile(game: &mut Game, source: CardId, donor: CardId, victim: CardId) {
    game.state.objects[source as usize].tapped = false;
    let action = inherited_link_action(game, source, donor, 0);
    act(game, action);
    act(
        game,
        Action::ChooseTarget {
            target: Target::Card(victim),
        },
    );
    pay(game);
}

fn exile_with_inherited_link(game: &mut Game, source: CardId, donor: CardId, victim: CardId) {
    queue_inherited_exile(game, source, donor, victim);
    settle(game);
    assert_eq!(game.object_view(victim).zone, Zone::Exile);
}

#[test]
fn two_vacuums_and_a_curator_have_separate_linked_exile_through_copy_and_sacrifice() {
    let mimic = named("Grizzly Bears");
    let copier = named("Opt");
    let _rules = fixture_rules::activate(&[(mimic, &MIMIC), (copier, &COPY_ABILITY)]);
    let mut game = scenario(PLAYER);
    let source = spawn(&mut game, PLAYER, mimic, Zone::Battlefield);
    let first_vacuum = animated_vacuum(&mut game);
    let second_vacuum = animated_vacuum(&mut game);
    let curator = put(&mut game, PLAYER, "Keen-Eyed Curator", Zone::Battlefield);
    let [first, second, curated, original] =
        ["Hill Giant", "Healer's Hawk", "Bear Cub", "Savannah Lions"]
            .map(|name| put(&mut game, PLAYER.other(), name, Zone::Graveyard));
    act(
        &mut game,
        Action::AnnounceActivate {
            card: second_vacuum,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(original),
        },
    );
    pay(&mut game);
    settle(&mut game);

    exile_with_inherited_link(&mut game, source, first_vacuum, first);
    exile_with_inherited_link(&mut game, source, second_vacuum, second);
    exile_with_inherited_link(&mut game, source, curator, curated);
    let source_ref = game.object_ref(source);
    let view = game.observe(PLAYER);
    let links = view
        .linked_exile
        .iter()
        .filter(|row| row.source == source_ref)
        .collect::<Vec<_>>();
    assert_eq!(links.len(), 3);
    let cohorts = links
        .iter()
        .map(|row| row.acquired_link_cohort.unwrap())
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(cohorts.len(), 3);
    let first_cohort = links[0].acquired_link_cohort;
    assert_eq!(links[0].exiled, game.object_ref(first));

    game.state.objects[source as usize].tapped = false;
    let return_first = inherited_link_action(&game, source, first_vacuum, 1);
    let checkpoint = game.snapshot();
    let index = game
        .legal_actions()
        .iter()
        .position(|action| *action == return_first)
        .unwrap();
    let mut indexed = game.clone();
    indexed
        .apply_index(PLAYER, indexed.revision(), index)
        .unwrap();
    act(&mut game, return_first);
    assert_eq!(game.snapshot(), indexed.snapshot());
    game.restore(&checkpoint).unwrap();
    game.apply_index(PLAYER, game.revision(), index).unwrap();
    assert_eq!(game.snapshot(), indexed.snapshot());
    pay(&mut game);
    assert_eq!(game.object_view(source).zone, Zone::Graveyard);
    let packet = game.state.stack.last().unwrap();
    assert_eq!(packet.source.unwrap().object, source_ref);
    assert_eq!(packet.acquired_link_cohort, first_cohort);
    let target = Target::Stack(packet.id);
    let spell = spawn(&mut game, PLAYER, copier, Zone::Hand);
    cast(&mut game, spell, Some(target));
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    let copied = game.state.stack.last().unwrap();
    assert!(copied.is_copy);
    assert_eq!(copied.acquired_link_cohort, first_cohort);
    settle(&mut game);
    assert_eq!(game.object_view(first).zone, Zone::Battlefield);
    assert_eq!(game.object_view(first).controller, PLAYER);
    assert_eq!(game.counter_count(first, CounterKind::Flying), 1);
    assert!(game.object_view(first).has_subtype("Spirit"));
    assert_eq!(stats(&game, first), (1, 1));
    for card in [second, curated, original] {
        assert_eq!(game.object_view(card).zone, Zone::Exile);
    }
}

#[test]
fn a_pair_inherited_through_another_creature_uses_its_own_linked_cohort() {
    let first = named("Grizzly Bears");
    let second = named("Bear Cub");
    let _rules = fixture_rules::activate(&[(first, &MIMIC), (second, &MIMIC)]);
    let mut game = scenario(PLAYER);
    let older = spawn(&mut game, PLAYER, first, Zone::Battlefield);
    let newer = spawn(&mut game, PLAYER, second, Zone::Battlefield);
    let vacuum = animated_vacuum(&mut game);
    let direct = put(&mut game, PLAYER.other(), "Hill Giant", Zone::Graveyard);
    let indirect = put(&mut game, PLAYER.other(), "Healer's Hawk", Zone::Graveyard);
    exile_with_inherited_link(&mut game, newer, vacuum, direct);
    exile_with_inherited_link(&mut game, newer, older, indirect);
    game.state.objects[newer as usize].tapped = false;
    let return_indirect = inherited_link_action(&game, newer, older, 1);
    act(&mut game, return_indirect);
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(newer).zone, Zone::Graveyard);
    assert_eq!(game.object_view(direct).zone, Zone::Exile);
    assert_eq!(game.object_view(indirect).zone, Zone::Battlefield);
}

#[test]
fn reanimation_breaks_an_inherited_link_only_if_the_donor_stops_being_a_creature() {
    let mimic = named("Grizzly Bears");
    let _rules = fixture_rules::activate(&[(mimic, &MIMIC)]);
    for interrupted in [true, false] {
        let mut game = scenario(PLAYER);
        let source = spawn(&mut game, PLAYER, mimic, Zone::Battlefield);
        let vacuum = put(&mut game, PLAYER, "Ghost Vacuum", Zone::Battlefield);
        let donor = game.object_ref(vacuum);
        put(&mut game, PLAYER, "High Fae Trickster", Zone::Battlefield);
        let first_animation = put(&mut game, PLAYER, "Puppet Crafting", Zone::Hand);
        let second_animation = put(&mut game, PLAYER, "Puppet Crafting", Zone::Hand);
        let removal = put(&mut game, PLAYER, "Disenchant", Zone::Hand);
        let [old_victim, queued_victim, new_victim] = ["Hill Giant", "Healer's Hawk", "Bear Cub"]
            .map(|name| put(&mut game, PLAYER.other(), name, Zone::Graveyard));
        let cohort = |game: &Game, card| {
            game.observe(PLAYER)
                .linked_exile
                .into_iter()
                .find(|row| row.exiled == game.object_ref(card))
                .unwrap()
                .acquired_link_cohort
                .unwrap()
        };

        cast(&mut game, first_animation, Some(Target::Card(vacuum)));
        settle(&mut game);
        let actions = [0, 1].map(|ability| inherited_link_action(&game, source, vacuum, ability));
        exile_with_inherited_link(&mut game, source, vacuum, old_victim);
        let old_cohort = cohort(&game, old_victim);
        queue_inherited_exile(&mut game, source, vacuum, queued_victim);
        let queued = game.state.stack.last().unwrap().id;
        let resolve_above_queued = |game: &mut Game| {
            act(game, Action::Pass);
            act(game, Action::Pass);
            assert_eq!(game.state.stack.len(), 1);
            let pending = &game.state.stack[0];
            assert_eq!(pending.id, queued);
            assert_eq!(pending.acquired_link_cohort, Some(old_cohort));
        };
        let reanimate = |game: &mut Game| {
            cast(game, second_animation, Some(Target::Card(vacuum)));
            resolve_above_queued(game);
        };

        if !interrupted {
            reanimate(&mut game);
        }
        cast(&mut game, removal, Some(Target::Card(first_animation)));
        resolve_above_queued(&mut game);
        assert_eq!(game.is_creature(vacuum), !interrupted);
        assert_eq!(game.object_ref(vacuum), donor);
        if interrupted {
            assert!(
                inherited(&game, source)
                    .iter()
                    .all(|row| row.donor != donor)
            );
            reanimate(&mut game);
        }
        assert_eq!(
            [0, 1].map(|ability| inherited_link_action(&game, source, vacuum, ability)),
            actions
        );
        settle(&mut game);
        assert_eq!(cohort(&game, queued_victim), old_cohort);

        exile_with_inherited_link(&mut game, source, vacuum, new_victim);
        assert_eq!(cohort(&game, new_victim) != old_cohort, interrupted);
        game.state.objects[source as usize].tapped = false;
        act(&mut game, actions[1].clone());
        pay(&mut game);
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        assert_eq!(
            matches!(game.state.pending, Pending::EntryTimestamp { .. }),
            !interrupted,
        );
        while matches!(game.state.pending, Pending::EntryTimestamp { .. }) {
            choose(&mut game, |action| {
                matches!(action, Action::ChooseEntryTimestamp { .. })
            });
        }
        settle(&mut game);
        assert_eq!(game.object_view(source).zone, Zone::Graveyard);
        assert_eq!(game.object_view(new_victim).zone, Zone::Battlefield);
        for old in [old_victim, queued_victim] {
            let destination = if interrupted {
                Zone::Exile
            } else {
                Zone::Battlefield
            };
            assert_eq!(game.object_view(old).zone, destination);
        }
    }
}

#[test]
fn a_nameless_manifest_donates_its_granted_ability_before_and_after_turning_up() {
    let mimic = named("Grizzly Bears");
    let _rules = fixture_rules::activate(&[(mimic, &MIMIC)]);
    let mut game = scenario(PLAYER);
    let source = spawn(&mut game, PLAYER, mimic, Zone::Battlefield);
    let ghired = put(
        &mut game,
        PLAYER,
        "Ghired, Mirror of the Wilds",
        Zone::Battlefield,
    );
    let marked = put(&mut game, PLAYER, "Hill Giant", Zone::Battlefield);
    let creature = put(&mut game, PLAYER, "Llanowar Elves", Zone::Library);
    let trick = put(&mut game, PLAYER, "Turn Inside Out", Zone::Hand);
    let removal = put(&mut game, PLAYER, "Murder", Zone::Hand);
    cast(&mut game, trick, Some(Target::Card(marked)));
    settle(&mut game);
    cast(&mut game, removal, Some(Target::Card(marked)));
    for _ in 0..4 {
        act(&mut game, Action::Pass);
    }
    assert_eq!(game.state.pending, Pending::Manifest { player: PLAYER });
    let library_object = game.object_ref(creature);
    act(
        &mut game,
        Action::ChooseManifest {
            object: library_object,
        },
    );
    settle(&mut game);

    let face_down = game.object_view(creature);
    let ghired_ref = game.object_ref(ghired);
    let ghired_card = game.object_view(ghired).card;
    assert_eq!(face_down.name, "");
    assert!(
        face_down
            .abilities
            .as_ref()
            .unwrap()
            .grants
            .iter()
            .any(|grant| { grant.grantor == ghired_ref && grant.ability == Some(0) })
    );
    let granted_by_ghired =
        |row: &InheritedAbilityView| row.definition == ghired_card && row.ability == 0;
    let borrowed = inherited(&game, source);
    assert!(
        borrowed
            .iter()
            .any(|row| row.donor == ghired_ref && granted_by_ghired(row))
    );
    assert!(
        borrowed
            .iter()
            .any(|row| row.donor == face_down.reference && granted_by_ghired(row))
    );

    choose(
        &mut game,
        |action| matches!(action, Action::BeginFaceUp { object, .. } if *object == face_down.reference),
    );
    choose(&mut game, |action| {
        matches!(action, Action::PayFaceUp { .. })
    });
    let face_up = game.object_view(creature);
    assert_eq!(face_up.reference, face_down.reference);
    assert_eq!(face_up.name, "Llanowar Elves");
    assert!(
        inherited(&game, source)
            .iter()
            .any(|row| { row.donor == face_up.reference && granted_by_ghired(row) })
    );
}
