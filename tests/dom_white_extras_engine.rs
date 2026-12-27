//! Shared Dominaria white target and battlefield-batch effects.
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::authored::CardRules, cards::*, engine::*};

const GREATEST_CREATURE: TargetPlan = TargetPlan::Single(TargetSpec::one(TargetRule::Filtered {
    base: &TargetRule::creature_you_control(),
    predicate: &TargetPredicate::GreatestPowerYouControl,
}));
const GREATER_CHAPTERS: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 1 },
            targets: GREATEST_CREATURE,
            program: &[Instruction::PutCounters {
                subject: Subject::Targets,
                kind: CounterKind::PlusOne,
                amount: 1,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 3 },
            targets: GREATEST_CREATURE,
            program: &[Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::FLYING
                    .union(Keywords::FIRST_STRIKE)
                    .union(Keywords::LIFELINK),
            }],
        },
    ],
    ..CardRules::EMPTY
};
const NEGATIVE_TWO: CardRules = CardRules {
    effect: Effect::Creature(-2, 5),
    ..CardRules::EMPTY
};
const NEGATIVE_THREE: CardRules = CardRules {
    effect: Effect::Creature(-3, 5),
    ..CardRules::EMPTY
};
const MASS_EXILE: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[Instruction::ExileNonlegendaryNonlands]),
    ..CardRules::EMPTY
};
const NAMED_ARTIFACTS: StatValue = StatValue::NamedCount {
    filter: CountFilter {
        zone: CountZone::Battlefield,
        relation: 0,
        kind: 16,
        exclude: 0,
        subtype: None,
        basic: false,
        other: false,
        cards_only: false,
    },
    name: "Arcane Signet",
};
const NAMED_MANA: ActivatedAbility = ActivatedAbility {
    origin: ActivationOrigin::Battlefield,
    guard: ActivationGuard::Always,
    cost: ActivationCost {
        tap: true,
        ..ActivationCost::ZERO
    },
    targets: TargetPlan::NONE,
    program: &[Instruction::AddMana(ManaProduction::ChoiceStat {
        colors: 1 << 5,
        amount: &NAMED_ARTIFACTS,
    })],
    once_per_turn: false,
    cycling: false,
    sorcery: false,
    exhaust: false,
};
const TAP_FOR_NAMED_MANA: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[NAMED_MANA],
    ..CardRules::EMPTY
};
const SACRIFICE_FOR_NAMED_MANA: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            sacrifice: true,
            ..NAMED_MANA.cost
        },
        ..NAMED_MANA
    }],
    ..CardRules::EMPTY
};

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn target(card: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(card),
    }
}

#[test]
fn greatest_power_target_uses_signed_ties_and_rechecks_the_board_at_resolution() {
    let saga = Card::from_name("The World Spell").unwrap();
    let tied = Card::from_name("Bear Cub").unwrap();
    let lower = Card::from_name("Centaur Courser").unwrap();
    let _rules = fixture_rules::activate(&[
        (saga, &GREATER_CHAPTERS),
        (tied, &NEGATIVE_TWO),
        (lower, &NEGATIVE_THREE),
    ]);
    let player = Player::P0;
    let mut game = scenario(player);
    let saga = spawn(&mut game, player, saga, Zone::Hand);
    let first = spawn(&mut game, player, tied, Zone::Battlefield);
    let second = spawn(&mut game, player, tied, Zone::Battlefield);
    let lower_creature = spawn(&mut game, player, lower, Zone::Battlefield);
    let opponent = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
    let growth = put(&mut game, player, "Titanic Growth", Zone::Hand);
    for _ in 0..128 {
        spawn(&mut game, player, lower, Zone::Battlefield);
    }
    assert_eq!(stats(&game, first).0, -2);
    assert_eq!(stats(&game, lower_creature).0, -3);
    cast(&mut game, saga, None);
    pass_pair(&mut game);
    Game::take_greatest_power_target_walks();
    let offered = game.legal_actions();
    assert_eq!(Game::take_greatest_power_target_walks(), 1);
    assert_eq!(
        offered
            .into_iter()
            .filter(|action| matches!(action, Action::ChooseTarget { .. }))
            .collect::<Vec<_>>(),
        vec![target(first), target(second)]
    );
    reject(&mut game, target(lower_creature));
    reject(&mut game, target(opponent));

    act(&mut game, target(first));
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    let mut changed = game.clone();
    cast(&mut changed, growth, Some(Target::Card(lower_creature)));
    settle(&mut changed);
    assert_eq!(stats(&changed, lower_creature).0, 1);
    assert_eq!(changed.counter_count(first, CounterKind::PlusOne), 0);
    assert_eq!(changed.counter_count(second, CounterKind::PlusOne), 0);
    settle(&mut game);
    assert_eq!(game.counter_count(first, CounterKind::PlusOne), 1);

    game.add_counter(saga, CounterKind::Lore, 1);
    game.begin_step(Step::Main1);
    game.give_priority();
    game.prepare_triggers();
    assert!(game.legal_actions().contains(&target(first)));
    reject(&mut game, target(second));
    act(&mut game, target(first));
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    settle(&mut game);
    assert!(
        game.keywords(first).contains(
            Keywords::FLYING
                .union(Keywords::FIRST_STRIKE)
                .union(Keywords::LIFELINK)
        )
    );
    assert!(!game.keywords(second).contains(Keywords::FLYING));
    assert_eq!(game.object_view(saga).zone, Zone::Graveyard);
}

#[test]
fn triumph_shares_one_artifact_count_across_karn_constructs_in_its_target_query() {
    const CONSTRUCT: Card = Card::from_catalogue_id(5345);
    let player = Player::P0;
    for (width, unrelated) in [(8, 96), (64, 224)] {
        let mut game = scenario(player);
        let karn = put(&mut game, player, "Karn, Scion of Urza", Zone::Hand);
        let triumph = put(&mut game, player, "Triumph of Gerrard", Zone::Hand);
        put(&mut game, player, "Short Sword", Zone::Battlefield);
        put(
            &mut game,
            player.other(),
            "Witching Well",
            Zone::Battlefield,
        );
        for _ in 0..unrelated {
            put(&mut game, player, "Bear Cub", Zone::Battlefield);
        }
        cast(&mut game, karn, None);
        settle(&mut game);
        act(
            &mut game,
            Action::AnnounceActivate {
                card: karn,
                ability: 2,
                counter_payment: Counters::default(),
            },
        );
        pay(&mut game);
        settle(&mut game);
        let first = game.controlled_token_ids(player).next().unwrap();
        assert_eq!(game.object_view(first).card, CONSTRUCT);
        let other_constructs: Vec<_> = (1..width)
            .map(|_| spawn(&mut game, player, CONSTRUCT, Zone::Battlefield))
            .collect();
        let last = *other_constructs.last().unwrap();
        let lower = other_constructs[0];
        game.add_counter(first, CounterKind::PlusOne, 1);
        game.add_counter(last, CounterKind::PlusOne, 1);
        cast(&mut game, triumph, None);
        pass_pair(&mut game);

        Game::take_greatest_power_target_walks();
        Game::take_controlled_artifact_count_rows();
        let menu = game.legal_actions();
        assert_eq!(Game::take_greatest_power_target_walks(), 1);
        assert_eq!(
            Game::take_controlled_artifact_count_rows(),
            game.state.objects.len(),
            "{width} Constructs should share one artifact walk"
        );
        assert_eq!(
            menu.into_iter()
                .filter(|action| matches!(action, Action::ChooseTarget { .. }))
                .collect::<Vec<_>>(),
            vec![target(first), target(last)],
        );
        let baseline = i128::from(width) + 1;
        assert_eq!(stats(&game, lower), (baseline, baseline));
        assert_eq!(stats(&game, first), (baseline + 1, baseline + 1));
        reject(&mut game, target(lower));
        act(&mut game, target(last));
        if game.legal_actions().contains(&Action::FinishTargets) {
            act(&mut game, Action::FinishTargets);
        }
        settle(&mut game);
        assert_eq!(game.counter_count(first, CounterKind::PlusOne), 1);
        assert_eq!(game.counter_count(last, CounterKind::PlusOne), 2);
    }
}

#[test]
fn triumph_shares_one_other_rat_count_across_rat_colony_targets() {
    let player = Player::P0;
    for (width, unrelated) in [(8, 96), (64, 224)] {
        let mut game = scenario(player);
        let triumph = put(&mut game, player, "Triumph of Gerrard", Zone::Hand);
        let first = put(&mut game, player, "Rat Colony", Zone::Hand);
        cast(&mut game, first, None);
        settle(&mut game);

        let kindred = put(&mut game, player, "Firdoch Core", Zone::Battlefield);
        put(&mut game, player.other(), "Firdoch Core", Zone::Battlefield);
        for _ in 0..unrelated {
            put(&mut game, player, "Bear Cub", Zone::Battlefield);
        }
        let others: Vec<_> = (1..width)
            .map(|_| put(&mut game, player, "Rat Colony", Zone::Battlefield))
            .collect();
        let last = *others.last().unwrap();
        let lower = others[0];
        game.add_counter(first, CounterKind::PlusOne, 1);
        game.add_counter(last, CounterKind::PlusOne, 1);
        cast(&mut game, triumph, None);
        pass_pair(&mut game);

        Game::take_greatest_power_target_walks();
        Game::take_controlled_rat_count_rows();
        let menu = game.legal_actions();
        assert_eq!(Game::take_greatest_power_target_walks(), 1);
        assert_eq!(
            Game::take_controlled_rat_count_rows(),
            game.state.objects.len(),
            "{width} Rat Colonies should share one Rat count walk"
        );
        assert_eq!(
            menu.into_iter()
                .filter(|action| matches!(action, Action::ChooseTarget { .. }))
                .collect::<Vec<_>>(),
            vec![target(first), target(last)],
        );
        assert!(!game.is_creature(kindred));
        assert!(game.has_subtype(kindred, "Rat"));
        let baseline = i128::from(width) + 2;
        assert_eq!(stats(&game, lower), (baseline, 1));
        assert_eq!(stats(&game, first), (baseline + 1, 2));
        reject(&mut game, target(lower));
        act(&mut game, target(last));
        if game.legal_actions().contains(&Action::FinishTargets) {
            act(&mut game, Action::FinishTargets);
        }
        settle(&mut game);
        assert_eq!(game.counter_count(first, CounterKind::PlusOne), 1);
        assert_eq!(game.counter_count(last, CounterKind::PlusOne), 2);
    }
}

#[test]
fn nonlegendary_nonland_exile_uses_live_types_and_one_simultaneous_batch() {
    let spell = Card::from_name("Root Snare").unwrap();
    let _rules = fixture_rules::activate(&[(spell, &MASS_EXILE)]);
    let player = Player::P0;
    let mut game = scenario(player);
    game.state.players[player.index()].mana = [20; 6];
    let observer = put(
        &mut game,
        player,
        "Ketramose, the New Dawn",
        Zone::Battlefield,
    );
    let oath = put(&mut game, player, "Oath of Kaya", Zone::Battlefield);
    let copy = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    let hall = put(&mut game, player, "Hall of Storm Giants", Zone::Battlefield);
    let plains = put(&mut game, player.other(), "Plains", Zone::Battlefield);
    let artifact = put(&mut game, player, "Witching Well", Zone::Battlefield);
    let enchantment = put(
        &mut game,
        player.other(),
        "Colossal Majesty",
        Zone::Battlefield,
    );
    let resistant = put(
        &mut game,
        player.other(),
        "Nullhide Ferox",
        Zone::Battlefield,
    );
    let polymorph = put(&mut game, player, "True Polymorph", Zone::Hand);
    let tokens = put(&mut game, player, "Raise the Alarm", Zone::Hand);
    let blast = spawn(&mut game, player, spell, Zone::Hand);
    let top = game.top_library_card(player).unwrap();

    announce(
        &mut game,
        polymorph,
        &[Target::Card(copy), Target::Card(observer)],
    );
    settle(&mut game);
    assert!(game.object_view(copy).is_legendary());
    act(
        &mut game,
        Action::AnnounceActivate {
            card: hall,
            ability: 1,
            counter_payment: Counters::default(),
        },
    );
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    settle(&mut game);
    assert_eq!(game.object_view(hall).kinds & 3, 3);
    cast(&mut game, tokens, None);
    settle(&mut game);
    let token_ids: Vec<_> = game.controlled_token_ids(player).collect();
    assert_eq!(token_ids.len(), 2);
    let excluded = [observer, oath, copy, hall, plains].map(|id| (id, game.object_ref(id)));

    cast(&mut game, blast, None);
    pass_pair(&mut game);
    for id in [artifact, enchantment, resistant] {
        assert_eq!(game.object_view(id).zone, Zone::Exile);
    }
    for id in token_ids {
        assert_eq!(game.object_view(id).zone, Zone::Outside);
    }
    for (id, reference) in excluded {
        assert_eq!(game.object_ref(id), reference);
        assert_eq!(game.object_view(id).zone, Zone::Battlefield);
    }
    let stack = game.observe(player).stack;
    assert_eq!(stack.len(), 1, "one exile batch triggers Ketramose once");
    assert_eq!(
        stack[0].source_identity().unwrap().0,
        game.object_ref(observer)
    );
    settle(&mut game);
    assert_eq!(game.object_view(top).zone, Zone::Hand);
    assert_eq!(game.state.players[player.index()].life, 19);
}

fn named_mana(card: CardId, amount: u32) -> Action {
    Action::ActivateMana {
        card,
        ability: 0,
        counter_payment: Counters::default(),
        payment: [0; 6],
        production: [0, 0, 0, 0, 0, amount],
    }
}

#[test]
fn named_artifact_mana_reuses_one_live_count_for_all_providers_in_the_menu() {
    let shard = Card::from_name("Arcane Signet").unwrap();
    let _rules = fixture_rules::activate(&[(shard, &TAP_FOR_NAMED_MANA)]);
    let player = Player::P0;
    for count in [8, 64] {
        let mut game = scenario(player);
        game.state.players[player.index()].mana = [0; 6];
        for _ in 0..192 {
            put(&mut game, player, "Bear Cub", Zone::Battlefield);
        }
        put(&mut game, player, "Witching Well", Zone::Battlefield);
        spawn(&mut game, player.other(), shard, Zone::Battlefield);
        let sources: Vec<_> = (0..count)
            .map(|_| spawn(&mut game, player, shard, Zone::Battlefield))
            .collect();

        Game::take_named_battlefield_count_rows();
        let actions = game.legal_actions();
        assert_eq!(
            Game::take_named_battlefield_count_rows(),
            game.state.objects.len(),
            "{count} producers should share one walk"
        );
        let mut activated = actions.iter().filter(|action| {
            matches!(action, Action::ActivateMana { production, .. } if production[5] != 0)
        });
        let action = named_mana(sources[0], count);
        for source in sources {
            assert_eq!(activated.next(), Some(&named_mana(source, count)));
        }
        assert_eq!(activated.next(), None);

        let index = actions
            .iter()
            .position(|candidate| *candidate == action)
            .unwrap();
        game.apply_index(player, game.revision(), index).unwrap();
        assert_eq!(game.state.players[player.index()].mana[5], count);
    }
}

#[test]
fn named_artifact_mana_counts_live_copies_and_uses_the_post_cost_payment_world() {
    let shard = Card::from_name("Arcane Signet").unwrap();
    let _rules = fixture_rules::activate(&[(shard, &SACRIFICE_FOR_NAMED_MANA)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = spawn(&mut game, player, shard, Zone::Battlefield);
    let spare = spawn(&mut game, player, shard, Zone::Battlefield);
    let opponent_shard = spawn(&mut game, player.other(), shard, Zone::Battlefield);
    let copy = put(&mut game, player, "Witching Well", Zone::Battlefield);
    let polymorph = put(&mut game, player, "True Polymorph", Zone::Hand);
    announce(
        &mut game,
        polymorph,
        &[Target::Card(copy), Target::Card(opponent_shard)],
    );
    settle(&mut game);
    assert_eq!(game.object_view(copy).name, "Arcane Signet");
    for id in [spare, copy, opponent_shard] {
        game.state.objects[id as usize].tapped = true;
    }
    put(&mut game, player, "Witching Well", Zone::Battlefield);
    game.state.players[player.index()].mana = [0; 6];
    let expensive = put(&mut game, player, "Skyscanner", Zone::Hand);
    let affordable = put(&mut game, player, "Steel Overseer", Zone::Hand);
    let three = Action::AnnounceCast { card: expensive };
    assert!(game.legal_actions().contains(&named_mana(source, 3)));
    let mut undersupplied = game.clone();
    // The actual mana continuation must use the post-cost output even if
    // the initial allocation quotes enough mana to open the announcement.
    if undersupplied.legal_actions().contains(&three) {
        act(&mut undersupplied, three.clone());
        reject(&mut undersupplied, named_mana(source, 3));
        reject(&mut undersupplied, named_mana(source, 0));
    } else {
        reject(&mut undersupplied, three.clone());
    }

    let mut control_changed = game.clone();
    control_changed.change_controller(control_changed.object_ref(opponent_shard), player);
    assert!(
        control_changed
            .legal_actions()
            .contains(&named_mana(source, 4))
    );
    act(&mut control_changed, three);
    act(&mut control_changed, named_mana(source, 4));
    assert_eq!(control_changed.state.players[player.index()].mana[5], 3);
    pay(&mut control_changed);
    settle(&mut control_changed);
    assert_eq!(
        control_changed.object_view(expensive).zone,
        Zone::Battlefield
    );

    act(&mut game, Action::AnnounceCast { card: affordable });
    act(&mut game, named_mana(source, 3));
    assert_eq!(game.object_view(source).zone, Zone::Graveyard);
    assert_eq!(game.state.players[player.index()].mana[5], 2);
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(affordable).zone, Zone::Battlefield);
    assert_eq!(game.state.players[player.index()].mana, [0; 6]);
}

#[test]
fn a_resolving_land_type_choice_adds_mana_without_replacing_printed_types_or_abilities() {
    let spell = Card::Shock;
    const RULES: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::Object {
                zone: TargetZone::Battlefield,
                kinds: 2,
                relation: 0,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            })),
            &[Instruction::AddTargetBasicLandTypeUntilCleanup],
        ),
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(spell, &RULES)]);
    let player = Player::P0;
    for name in ["Temple Garden", "Lair of the Hydra"] {
        let mut game = scenario(player);
        let land = put(&mut game, player, name, Zone::Battlefield);
        let spell = spawn(&mut game, player, spell, Zone::Hand);
        cast(&mut game, spell, Some(Target::Card(land)));
        pass_pair(&mut game);
        assert!(
            matches!(game.state.pending, Pending::ResolutionBasicLandType { player: actor, replace: false } if actor == player)
        );
        act(
            &mut game,
            Action::ChooseBasicLandType {
                land_type: BasicLandType::Swamp,
            },
        );
        assert!(game.has_subtype(land, "Swamp"));
        if name == "Temple Garden" {
            assert!(game.has_subtype(land, "Forest"));
            assert!(game.has_subtype(land, "Plains"));
        } else {
            assert!(game.legal_actions().iter().any(|action| {
                matches!(action, Action::AnnounceActivate { card, .. } if *card == land)
            }));
        }
        let mut tap = game.clone();
        let mana_before = tap.state.players[player.index()].mana[2];
        let production = [0, 0, 1, 0, 0, 0];
        let grant = Action::TapGrantedMana {
            card: land,
            grantor: tap.object_ref(land),
            production,
        };
        let action = if tap.legal_actions().contains(&grant) {
            grant
        } else {
            Action::TapMana { card: land }
        };
        act(&mut tap, action);
        assert_eq!(
            tap.state.players[player.index()].mana[2],
            mana_before + 1,
            "{name}"
        );
        game.begin_step(Step::Cleanup);
        game.finish_cleanup();
        assert!(!game.has_subtype(land, "Swamp"));
    }
}
