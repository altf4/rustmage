//! Projected entry replacements and actual cast receipts.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const PRIEST: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLASH,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::ExileUncastCreatureEntries],
    }],
    ..CardRules::EMPTY
};

const DEVOURER: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    extras: &CardExtras {
        devour: Some(DevourSpec {
            kinds: 1,
            counters_per_permanent: 2,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

#[test]
fn inclusive_entry_exile_replaces_tokens_without_erasing_creation_or_real_casts() {
    const REPLACE: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[Instruction::ExileUncastCreatureEntriesIncludingTokensUntilCleanup],
        ),
        ..CardRules::EMPTY
    };
    const CREATE: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[Instruction::create_tokens(Card(5318), 1)],
        ),
        ..CardRules::EMPTY
    };
    const OBSERVER: CardRules = CardRules {
        effect: Effect::Creature(3, 3),
        triggers: &[TriggeredAbility::untargeted(
            TriggerCondition::YouCreateTokenWithSubtype("Soldier"),
            &[Instruction::gain_life(1)],
        )],
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[
        (Card::from_name("Opt").unwrap(), &REPLACE),
        (Card::from_name("Raise the Alarm").unwrap(), &CREATE),
        (Card::HillGiant, &OBSERVER),
    ]);
    let player = Player::P0;
    let enemy = player.other();
    let mut game = scenario(player);
    put(&mut game, player, "Hill Giant", Zone::Battlefield);
    put(&mut game, player, "Impact Tremors", Zone::Battlefield);
    let replacement = put(&mut game, player, "Opt", Zone::Hand);
    cast(&mut game, replacement, None);
    let source = game.object_ref(replacement);
    settle(&mut game);
    for viewer in [player, enemy] {
        assert_eq!(
            game.observe(viewer).uncast_creature_token_entry_exile,
            Some(source)
        );
        let entrant = put(&mut game, viewer, "Bear Cub", Zone::Graveyard);
        game.move_object(entrant, Zone::Battlefield);
        assert_eq!(game.object_view(entrant).zone, Zone::Exile);
    }

    let own_creation = put(&mut game, player, "Raise the Alarm", Zone::Hand);
    let opposing_creation = put(&mut game, enemy, "Raise the Alarm", Zone::Hand);
    cast(&mut game, own_creation, None);
    act(&mut game, Action::Pass);
    cast(&mut game, opposing_creation, None);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, STARTING_LIFE + 1);
    assert_eq!(game.state.players[enemy.index()].life, STARTING_LIFE);
    let has_creature_token = |game: &Game| {
        game.observe(player).objects.iter().any(|object| {
            object.zone == Zone::Battlefield && object.is_token() && object.is_creature()
        })
    };
    assert!(!has_creature_token(&game));

    let actual = put(&mut game, player, "Thraben Inspector", Zone::Hand);
    let duplicate = put(&mut game, player, "Double Major", Zone::Hand);
    cast(&mut game, actual, None);
    if game.actor() != Some(player) {
        act(&mut game, Action::Pass);
    }
    cast(&mut game, duplicate, Some(Target::Spell(actual)));
    for _ in 0..2 {
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
    }
    // Double Major and its copy have resolved, with no creature entry.
    assert_eq!(game.state.pending, Pending::Priority);
    assert_eq!(game.object_view(actual).zone, Zone::Stack);
    assert!(!has_creature_token(&game));
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    // The actual Inspector has an investigate trigger as well as Tremors.
    assert!(matches!(
        game.state.pending,
        Pending::OrderTriggers { player: Player::P0 }
    ));
    while matches!(game.state.pending, Pending::OrderTriggers { .. }) {
        choose(&mut game, |action| {
            matches!(action, Action::PutTrigger { .. })
        });
    }
    settle(&mut game);
    assert_eq!(game.object_view(actual).zone, Zone::Battlefield);
    assert!(game.state.objects[actual as usize].entered_from_cast_spell);
    assert!(!has_creature_token(&game));
    assert!(game.observe(player).objects.iter().any(|object| {
        object.zone == Zone::Battlefield && object.is_token() && object.has_subtype("Clue")
    }));
    assert_eq!(game.state.players[enemy.index()].life, STARTING_LIFE - 1);

    game.finish_cleanup();
    assert!(
        game.observe(enemy)
            .uncast_creature_token_entry_exile
            .is_none()
    );
}

#[test]
fn priest_observes_projected_entries_from_the_prebatch_battlefield() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &PRIEST)]);
    let player = Player::P0;
    let enemy = player.other();
    let mut game = scenario(player);
    let priest = put(&mut game, player, "Hill Giant", Zone::Graveyard);
    let companion = put(&mut game, enemy, "Grizzly Bears", Zone::Hand);
    game.stage_entries(
        [priest, companion]
            .map(|id| game.entry_move(id, Zone::Battlefield, false))
            .to_vec(),
        None,
    );
    assert!(!game.advance_entries());
    for id in [priest, companion] {
        assert_eq!(game.object_view(id).zone, Zone::Battlefield);
    }

    let other_priest = put(&mut game, enemy, "Hill Giant", Zone::Hand);
    let raw = game.move_object(other_priest, Zone::Battlefield);
    assert!(raw.moved && !raw.was_cast);
    assert_eq!(raw.destination, Zone::Exile);

    // This physical creature is entering as a noncreature artifact.
    let artifact = put(&mut game, player, "Bear Cub", Zone::Graveyard);
    let mut entry = game.entry_move(artifact, Zone::Battlefield, true);
    entry.artifact_return = true;
    game.stage_entries(vec![entry], None);
    assert!(!game.advance_entries());
    assert_eq!(game.object_view(artifact).zone, Zone::Battlefield);
    assert!(!game.object_view(artifact).is_creature());

    // Spark Rupture makes the planeswalker a creature using its starting
    // loyalty counters in the pre-entry characteristic world.
    put(&mut game, enemy, "Spark Rupture", Zone::Battlefield);
    let walker = put(
        &mut game,
        enemy,
        "Ajani, Caller of the Pride",
        Zone::Graveyard,
    );
    game.stage_entries(
        vec![game.entry_move(walker, Zone::Battlefield, false)],
        None,
    );
    assert!(!game.advance_entries());
    assert_eq!(game.object_view(walker).zone, Zone::Exile);

    let exact_priest = game.object_ref(priest);
    game.remove_abilities_exact(
        &[exact_priest],
        exact_priest,
        player,
        AnimationDuration::EndOfTurn,
    );
    let unaffected = put(&mut game, enemy, "Bear Cub", Zone::Hand);
    game.move_object(unaffected, Zone::Battlefield);
    assert_eq!(game.object_view(unaffected).zone, Zone::Battlefield);
}

#[test]
fn priest_distinguishes_uncast_returns_casts_and_permanent_spell_copies() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &PRIEST)]);
    let player = Player::P0;
    let mut game = scenario(player);
    put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
    let returning = put(&mut game, player, "Bear Cub", Zone::Graveyard);
    let spell = put(&mut game, player, "Recommission", Zone::Hand);
    cast(&mut game, spell, Some(Target::Card(returning)));
    act(&mut game, Action::Pass);
    let saved = game.snapshot();
    let index = game
        .legal_actions()
        .iter()
        .position(|action| *action == Action::Pass)
        .unwrap();
    let mut indexed = game.clone();
    indexed
        .apply_index(game.actor().unwrap(), game.revision(), index)
        .unwrap();
    act(&mut game, Action::Pass);
    assert_eq!(indexed.snapshot(), game.snapshot());
    indexed.restore(&saved).unwrap();
    assert_eq!(indexed.snapshot(), saved);
    assert_eq!(game.object_view(returning).zone, Zone::Exile);

    // A discard replacement can create an uncast entry effect too.
    let baloth = put(&mut game, player, "Obstinate Baloth", Zone::Hand);
    game.discard_batch_caused(&[baloth], None, Some(player.other()));
    assert!(!game.advance_entries());
    game.prepare_triggers();
    settle(&mut game);
    assert_eq!(game.object_view(baloth).zone, Zone::Exile);
    assert_eq!(game.state.players[player.index()].life, STARTING_LIFE);

    let actual = put(&mut game, player, "Grizzly Bears", Zone::Hand);
    let duplicate = put(&mut game, player, "Double Major", Zone::Hand);
    cast(&mut game, actual, None);
    if game.actor() != Some(player) {
        act(&mut game, Action::Pass);
    }
    cast(&mut game, duplicate, Some(Target::Spell(actual)));
    settle(&mut game);
    assert_eq!(game.object_view(actual).zone, Zone::Battlefield);
    assert!(game.state.objects[actual as usize].entered_from_cast_spell);
    let copies: Vec<_> = game
        .state
        .objects
        .iter()
        .enumerate()
        .filter(|(_, row)| row.zone == Zone::Battlefield)
        .map(|(id, _)| game.object_view(id as CardId))
        .filter(ObjectView::is_token)
        .collect();
    assert_eq!(copies.len(), 1);
    assert_eq!(copies[0].card, Card::GrizzlyBears);
    assert!(!game.state.objects[copies[0].id as usize].entered_from_cast_spell);
    game.move_object(actual, Zone::Graveyard);
    game.move_object(actual, Zone::Battlefield);
    assert_eq!(game.object_view(actual).zone, Zone::Exile);

    let paid = put(&mut game, player, "Tenacious Underdog", Zone::Graveyard);
    let paid_reference = game.object_ref(paid);
    act(
        &mut game,
        Action::AnnounceBlitz {
            object: paid_reference,
        },
    );
    act(&mut game, Action::BeginOrderedCosts);
    for cost in [CastCostClause::Life(2), CastCostClause::Mana] {
        let costs = game
            .state
            .announcing
            .as_ref()
            .unwrap()
            .cast_costs
            .as_ref()
            .unwrap();
        let index = costs
            .clauses
            .iter()
            .position(|row| !row.paid && row.clause == cost)
            .unwrap();
        act(
            &mut game,
            Action::ChooseCastCost {
                clause: index.try_into().unwrap(),
            },
        );
    }
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, STARTING_LIFE - 2);
    assert_eq!(game.object_view(paid).zone, Zone::Battlefield);
    assert!(game.state.objects[paid as usize].entered_from_cast_spell);
}

#[test]
fn devour_or_external_exile_may_be_applied_first_to_an_uncast_entry() {
    let _rules =
        fixture_rules::activate(&[(Card::HillGiant, &PRIEST), (Card::GrizzlyBears, &DEVOURER)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let priest = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let fodder = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let entrant = put(&mut game, player, "Grizzly Bears", Zone::Graveyard);
    let companion = put(&mut game, player, "Bear Cub", Zone::Graveyard);
    let external = Action::ChooseEntryReplacement {
        source: game.object_ref(priest),
        intrinsic: false,
    };
    let devour = Action::ChooseEntryReplacement {
        source: game.object_ref(entrant),
        intrinsic: true,
    };
    game.stage_entries(
        [entrant, companion]
            .map(|id| game.entry_move(id, Zone::Battlefield, false))
            .to_vec(),
        None,
    );
    assert!(game.advance_entries());
    let object = game.object_ref(entrant);
    act(&mut game, Action::ChooseEntryReplacementEntrant { object });
    assert_eq!(
        game.observe(player)
            .entry_replacement_order
            .unwrap()
            .entrant,
        game.object_ref(entrant)
    );
    assert!(game.legal_actions().contains(&devour));
    assert!(game.legal_actions().contains(&external));
    let saved = game.snapshot();
    let mut indexed = game.clone();
    let index = game
        .legal_actions()
        .iter()
        .position(|action| *action == devour)
        .unwrap();
    indexed.apply_index(player, game.revision(), index).unwrap();
    act(&mut game, devour);
    assert_eq!(game.snapshot(), indexed.snapshot());
    let devour_picks = game.observe(player).entry_devour.unwrap().candidates;
    assert_eq!(
        devour_picks,
        [game.object_ref(priest), game.object_ref(fodder)]
    );
    reject(&mut game, external.clone());
    let mut devour_other = game.clone();
    let other = devour_other.object_ref(fodder);
    act(
        &mut devour_other,
        Action::ChooseEntryDevour { object: other },
    );
    act(&mut devour_other, Action::FinishEntryDevour);
    assert_eq!(devour_other.object_view(fodder).zone, Zone::Graveyard);
    assert_eq!(devour_other.object_view(entrant).zone, Zone::Exile);
    assert_eq!(devour_other.object_view(companion).zone, Zone::Exile);

    let consumed = game.object_ref(priest);
    act(&mut game, Action::ChooseEntryDevour { object: consumed });
    act(&mut game, Action::FinishEntryDevour);
    assert_eq!(game.object_view(priest).zone, Zone::Graveyard);
    assert_eq!(game.object_view(fodder).zone, Zone::Battlefield);
    assert_eq!(game.object_view(entrant).zone, Zone::Battlefield);
    assert_eq!(game.object_view(companion).zone, Zone::Battlefield);
    assert_eq!(game.counter_count(entrant, CounterKind::PlusOne), 2);

    indexed.restore(&saved).unwrap();
    act(&mut indexed, external);
    assert_eq!(indexed.object_view(priest).zone, Zone::Battlefield);
    assert_eq!(indexed.object_view(fodder).zone, Zone::Battlefield);
    assert_eq!(indexed.object_view(entrant).zone, Zone::Exile);
    assert_eq!(indexed.object_view(companion).zone, Zone::Exile);
}

#[test]
fn a_copy_entry_changes_the_available_replacements_before_ordering_them() {
    let _rules =
        fixture_rules::activate(&[(Card::HillGiant, &PRIEST), (Card::GrizzlyBears, &DEVOURER)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let priest = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let model = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let land = put(&mut game, player, "Forest", Zone::Battlefield);
    let clone = put(&mut game, player, "Moritte of the Frost", Zone::Graveyard);
    game.stage_entries(vec![game.entry_move(clone, Zone::Battlefield, false)], None);
    assert!(game.advance_entries());
    assert!(matches!(game.state.pending, Pending::EntryCopy { .. }));

    let mut creature = game.clone();
    let reference = creature.object_ref(model);
    act(
        &mut creature,
        Action::ChooseEntryCopy {
            object: Some(reference),
        },
    );
    assert!(creature.observe(player).entry_replacement_order.is_some());
    let source = creature.object_ref(priest);
    act(
        &mut creature,
        Action::ChooseEntryReplacement {
            source,
            intrinsic: false,
        },
    );
    assert_eq!(creature.object_view(clone).zone, Zone::Exile);

    let reference = game.object_ref(land);
    act(
        &mut game,
        Action::ChooseEntryCopy {
            object: Some(reference),
        },
    );
    assert_eq!(game.object_view(clone).zone, Zone::Battlefield);
    assert!(!game.object_view(clone).is_creature());
    assert!(game.observe(player).entry_replacement_order.is_none());
}

fn recommission(game: &mut Game, player: Player, card: CardId) {
    let spell = put(game, player, "Recommission", Zone::Hand);
    cast(game, spell, Some(Target::Card(card)));
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn priest_and_dragons_disciple_allow_either_order_without_leaking_a_dragon() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &PRIEST)]);
    let player = Player::P0;
    let rival = player.other();
    for dragon_in_hand in [false, true] {
        let mut game = scenario(player);
        let priest = put(&mut game, rival, "Hill Giant", Zone::Battlefield);
        let disciple = put(&mut game, player, "Dragon's Disciple", Zone::Graveyard);
        let hand_card = put(
            &mut game,
            player,
            if dragon_in_hand {
                "Shivan Dragon"
            } else {
                "Forest"
            },
            Zone::Hand,
        );
        let exact_hand = game.object_ref(hand_card);
        let exact_disciple = game.object_ref(disciple);
        recommission(&mut game, player, disciple);

        let exile_first = Action::ChooseEntryReplacement {
            source: game.object_ref(priest),
            intrinsic: false,
        };
        let reveal_first = Action::ChooseEntryReplacement {
            source: exact_disciple,
            intrinsic: true,
        };
        let choices: Vec<_> = game
            .legal_actions()
            .into_iter()
            .filter(|action| matches!(action, Action::ChooseEntryReplacement { .. }))
            .collect();
        assert_eq!(choices, [reveal_first.clone(), exile_first.clone()]);
        assert_eq!(
            game.observe(rival).entry_replacement_order.unwrap().entrant,
            exact_disciple
        );
        assert!(!game.observe(rival).known_hand.contains(&exact_hand));

        let mut exiled = game.clone();
        act(&mut exiled, exile_first);
        assert_eq!(exiled.object_view(disciple).zone, Zone::Exile);
        assert!(!exiled.observe(rival).known_hand.contains(&exact_hand));
        assert_eq!(exiled.state.pending, Pending::Priority);

        let saved = game.snapshot();
        let revision = game.revision();
        let raw_index = game
            .legal_actions()
            .iter()
            .position(|action| *action == reveal_first)
            .unwrap();
        let mut indexed = game.clone();
        indexed.apply_index(player, revision, raw_index).unwrap();
        act(&mut game, reveal_first);
        assert_eq!(indexed.snapshot(), game.snapshot());
        assert_eq!(game.object_view(disciple).zone, Zone::Graveyard);
        assert_eq!(game.state.pending, Pending::EntryBehold { player });
        assert!(!game.observe(rival).known_hand.contains(&exact_hand));

        let reveal = Action::ChooseEntryBehold {
            object: Some(exact_hand),
        };
        let mut declined = game.clone();
        act(&mut declined, Action::ChooseEntryBehold { object: None });
        assert_eq!(declined.object_view(disciple).zone, Zone::Exile);
        assert!(!declined.observe(rival).known_hand.contains(&exact_hand));
        if dragon_in_hand {
            act(&mut game, reveal);
            assert_eq!(game.object_view(disciple).zone, Zone::Exile);
            assert!(game.observe(rival).known_hand.contains(&exact_hand));
            assert_eq!(game.counter_count(disciple, CounterKind::PlusOne), 0);
        } else {
            reject(&mut game, reveal);
        }
        indexed.restore(&saved).unwrap();
        assert_eq!(indexed.snapshot(), saved);
    }
}

#[test]
fn priest_can_resolve_before_or_after_an_intrinsic_entry_life_payment() {
    const LIFE_ENTRY: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        entry: EntryTapped::PayLife(2),
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[
        (Card::HillGiant, &PRIEST),
        (Card::GrizzlyBears, &LIFE_ENTRY),
    ]);
    let player = Player::P0;
    let mut game = scenario(player);
    let priest = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
    let creature = put(&mut game, player, "Grizzly Bears", Zone::Graveyard);
    recommission(&mut game, player, creature);
    let mut exiled = game.clone();
    let exile_first = Action::ChooseEntryReplacement {
        source: game.object_ref(priest),
        intrinsic: false,
    };
    act(&mut exiled, exile_first);
    assert_eq!(exiled.state.players[player.index()].life, STARTING_LIFE);

    let payment_first = Action::ChooseEntryReplacement {
        source: game.object_ref(creature),
        intrinsic: true,
    };
    act(&mut game, payment_first);
    assert_eq!(game.state.pending, Pending::EntryLife { player });
    let mut unpaid = game.clone();
    act(&mut unpaid, Action::ChooseEntryLife { pay: false });
    assert_eq!(unpaid.state.players[player.index()].life, STARTING_LIFE);

    act(&mut game, Action::ChooseEntryLife { pay: true });
    assert_eq!(game.state.players[player.index()].life, STARTING_LIFE - 2);
    for branch in [game, exiled, unpaid] {
        assert_eq!(branch.object_view(creature).zone, Zone::Exile);
    }
}

#[test]
fn simultaneous_reveal_and_devour_order_choices_follow_active_player_first() {
    let _rules =
        fixture_rules::activate(&[(Card::HillGiant, &PRIEST), (Card::GrizzlyBears, &DEVOURER)]);
    for active in [Player::P0, Player::P1] {
        let mut game = scenario(active);
        let priest = put(&mut game, Player::P1, "Hill Giant", Zone::Battlefield);
        let disc = put(&mut game, Player::P0, "Dragon's Disciple", Zone::Graveyard);
        let devourer = put(&mut game, Player::P1, "Grizzly Bears", Zone::Graveyard);
        let dragon = put(&mut game, Player::P0, "Shivan Dragon", Zone::Hand);
        let disclose = Action::ChooseEntryBehold {
            object: Some(game.object_ref(dragon)),
        };
        let reveal_first = Action::ChooseEntryReplacement {
            source: game.object_ref(disc),
            intrinsic: true,
        };
        let exile_first = Action::ChooseEntryReplacement {
            source: game.object_ref(priest),
            intrinsic: false,
        };
        game.stage_entries(
            [disc, devourer]
                .map(|id| game.entry_move(id, Zone::Battlefield, false))
                .to_vec(),
            None,
        );
        assert!(game.advance_entries());
        assert_eq!(game.actor(), Some(active));
        if active == Player::P0 {
            act(&mut game, reveal_first);
            act(&mut game, disclose);
            assert_eq!(game.actor(), Some(Player::P1));
            act(&mut game, exile_first);
        } else {
            act(&mut game, exile_first);
            assert_eq!(game.actor(), Some(Player::P0));
            act(&mut game, reveal_first);
            act(&mut game, disclose);
        }
        for entrant in [disc, devourer] {
            assert_eq!(game.object_view(entrant).zone, Zone::Exile);
        }
    }
}

#[test]
fn peaceful_entrants_reuse_the_replacement_group_and_selected_order() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &PRIEST)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let priest = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let ids = (0..24)
        .map(|_| put(&mut game, player, "Anointed Peacekeeper", Zone::Graveyard))
        .collect::<Vec<_>>();
    let expected = ids
        .iter()
        .map(|&id| game.object_ref(id))
        .collect::<Vec<_>>();
    let moves = ids
        .iter()
        .map(|&id| game.entry_move(id, Zone::Battlefield, false))
        .collect();
    game.stage_entries(moves, None);
    assert!(game.advance_entries());
    let before = game.snapshot();
    Game::take_relation_reads();
    let view = game.observe(player);
    let checks = Game::take_relation_reads();
    assert_eq!(view.entry_replacement_entrants.unwrap(), expected);
    assert!(
        game.observe(player.other())
            .entry_replacement_entrants
            .is_none()
    );
    let last = *expected.last().unwrap();
    let choice = Action::ChooseEntryReplacementEntrant { object: last };
    let i = view.actions.iter().position(|a| *a == choice).unwrap();
    let mut indexed = game.clone();
    indexed.apply_index(player, indexed.revision(), i).unwrap();
    act(&mut game, choice);
    assert_eq!(indexed.snapshot(), game.snapshot());
    Game::take_relation_reads();
    let order = game.observe(player).entry_replacement_order.unwrap();
    let after = Game::take_relation_reads();
    assert_eq!(order.entrant, last);
    assert_eq!(
        (checks, after),
        (0, 0),
        "do not preview this batch again to list the pending choice"
    );
    let exile = Action::ChooseEntryReplacement {
        source: game.object_ref(priest),
        intrinsic: false,
    };
    act(&mut game, exile);
    assert!(
        !game
            .observe(player)
            .entry_replacement_entrants
            .unwrap()
            .contains(&last)
    );
    game.restore(&before).unwrap();
    assert_eq!(
        game.observe(player).entry_replacement_entrants.unwrap(),
        expected
    );
}

#[test]
fn one_controller_chooses_which_exact_entrant_applies_its_replacements_first() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &PRIEST)]);
    let player = Player::P0;
    for reverse in [false, true] {
        let mut game = scenario(player);
        let priest = put(&mut game, player, "Hill Giant", Zone::Battlefield);
        put(
            &mut game,
            player,
            "Ashaya, Soul of the Wild",
            Zone::Battlefield,
        );
        let devourer = put(&mut game, player, "Famished Worldsire", Zone::Graveyard);
        let disciple = put(&mut game, player, "Dragon's Disciple", Zone::Graveyard);
        let from_priest = game.object_ref(priest);
        let world = game.object_ref(devourer);
        let dragon = game.object_ref(disciple);
        let mut entrants = [devourer, disciple];
        if reverse {
            entrants.reverse();
        }
        game.stage_entries(
            entrants
                .map(|id| game.entry_move(id, Zone::Battlefield, false))
                .to_vec(),
            None,
        );
        assert!(game.advance_entries());
        let shown = game.observe(player).entry_replacement_entrants.unwrap();
        assert_eq!(shown.len(), 2);
        assert!(shown.contains(&world) && shown.contains(&dragon));
        assert!(
            game.observe(player.other())
                .entry_replacement_entrants
                .is_none()
        );
        reject(
            &mut game,
            Action::ChooseEntryReplacementEntrant {
                object: from_priest,
            },
        );

        let saved = game.snapshot();
        let mut indexed = game.clone();
        let choose_entrant = |object| Action::ChooseEntryReplacementEntrant { object };
        let choice = choose_entrant(dragon);
        let action_index = game
            .legal_actions()
            .iter()
            .position(|action| *action == choice)
            .unwrap();
        indexed
            .apply_index(player, game.revision(), action_index)
            .unwrap();
        act(&mut game, choice);
        assert_eq!(game.snapshot(), indexed.snapshot());
        assert_eq!(
            game.observe(player)
                .entry_replacement_order
                .unwrap()
                .entrant,
            dragon
        );

        let exile_first = Action::ChooseEntryReplacement {
            source: from_priest,
            intrinsic: false,
        };
        let devour_first = Action::ChooseEntryReplacement {
            source: world,
            intrinsic: true,
        };
        let eat_priest = Action::ChooseEntryDevour {
            object: from_priest,
        };
        act(&mut game, exile_first);
        act(&mut game, devour_first.clone());
        act(&mut game, eat_priest.clone());
        act(&mut game, Action::FinishEntryDevour);
        assert_eq!(game.object_view(disciple).zone, Zone::Exile);
        assert_eq!(game.object_view(devourer).zone, Zone::Battlefield);
        assert_eq!(game.object_view(priest).zone, Zone::Graveyard);

        indexed.restore(&saved).unwrap();
        assert_eq!(indexed.snapshot(), saved);
        act(&mut indexed, choose_entrant(world));
        act(&mut indexed, devour_first);
        act(&mut indexed, eat_priest);
        act(&mut indexed, Action::FinishEntryDevour);
        assert_eq!(indexed.state.pending, Pending::EntryBehold { player });
        act(&mut indexed, Action::ChooseEntryBehold { object: None });
        for id in [disciple, devourer] {
            assert_eq!(indexed.object_view(id).zone, Zone::Battlefield);
        }
        assert_eq!(indexed.object_view(priest).zone, Zone::Graveyard);
    }
}

#[test]
fn priest_orders_public_entry_names_and_private_hand_looks_before_exile() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &PRIEST)]);
    let player = Player::P0;
    let rival = player.other();
    let shock = EntryChoiceValue::CardName(rustmage::CardName::from_name("Shock").unwrap());
    for (name, choice, sees_hand) in [
        ("Anointed Peacekeeper", shock, true),
        (
            "Arachne, Psionic Weaver",
            EntryChoiceValue::CardType(NoncreatureCardType::Instant),
            true,
        ),
        ("Silverquill Silencer", shock, false),
    ] {
        let mut game = scenario(player);
        let priest = put(&mut game, rival, "Hill Giant", Zone::Battlefield);
        let entrant = put(&mut game, player, name, Zone::Graveyard);
        let hidden = put(&mut game, rival, "Shock", Zone::Hand);
        let hidden_ref = game.object_ref(hidden);
        recommission(&mut game, player, entrant);

        assert!(game.observe(player).entry_value.is_none());
        let mut exiled = game.clone();
        let exile = Action::ChooseEntryReplacement {
            source: game.object_ref(priest),
            intrinsic: false,
        };
        let entry_choice = Action::ChooseEntryReplacement {
            source: game.object_ref(entrant),
            intrinsic: true,
        };
        act(&mut exiled, exile);
        assert_eq!(exiled.object_view(entrant).zone, Zone::Exile);
        assert!(exiled.observe(player).entry_value.is_none());
        assert!(
            !exiled
                .observe(player)
                .objects
                .iter()
                .any(|o| o.reference == hidden_ref)
        );

        act(&mut game, entry_choice);
        let private = game.observe(player).entry_value.unwrap();
        assert_eq!(private.object, game.object_ref(entrant));
        assert_eq!(
            private.opponent_hand.map(|cards| cards
                .into_iter()
                .map(|card| card.reference)
                .collect::<Vec<_>>()),
            sees_hand.then_some(vec![hidden_ref])
        );
        assert!(
            game.observe(rival)
                .entry_value
                .unwrap()
                .opponent_hand
                .is_none()
        );
        act(&mut game, Action::ChooseEntryValue { value: choice });
        assert_eq!(game.object_view(entrant).zone, Zone::Exile);
        assert!(game.observe(player).entry_value.is_none());
        assert!(
            !game
                .observe(player)
                .objects
                .iter()
                .any(|o| o.reference == hidden_ref)
        );
        assert!(game.entry_value(game.object_ref(entrant)).is_none());
    }
}
