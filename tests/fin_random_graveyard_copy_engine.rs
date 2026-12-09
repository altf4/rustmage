//! Owned random graveyard exile and sequential tapped-copy entries.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::engine::zone_replacements;
use rustmage_core::rng::Rng;
use rustmage_core::{cards::*, engine::*};

const RANDOM_COPY: CardRules = CardRules {
    effect: Effect::Creature(7, 7),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEntersOrAttacks,
        targets: TargetPlan::NONE,
        program: &[Instruction::CopyRandomGraveyardPermanentUntilNonland],
    }],
    ..CardRules::EMPTY
};

const HELLRAISER_REDUCTION: SpellReduction = SpellReduction {
    source_only: true,
    filter: CastFilter::Any,
    amount: SpellReductionAmount::Stat {
        value: StatValue::AtLeast {
            value: &StatValue::GraveyardCards,
            minimum: 9,
        },
        factor: 3,
    },
    turn: CostTurn::Any,
    guard: StepGuard::Always,
};
const RANDOM_FREE_COPY: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::ExileRandomGraveyardRemember(3),
            Instruction::CopyRememberedExileCastFree { excluded_kinds: 3 },
        ],
    }],
    extras: &CardExtras {
        cost_reductions: &[HELLRAISER_REDUCTION],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

const LANDFALL: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::LandEntersYou,
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 1)],
    }],
    ..CardRules::EMPTY
};

const ENTERING_CREATURE: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    enters: InitialCounters {
        plus_one: 1,
        ..CardRules::EMPTY.enters
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 3)],
    }],
    ..CardRules::EMPTY
};

const OPPOSING_ENTRY: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::CreatureEnters {
            relation: CastRelation::Opponent,
            other: true,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 7)],
    }],
    ..CardRules::EMPTY
};
const EXILE_CARD_CHECK_KIND: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    activated: &[ActivatedAbility {
        cost: ActivationCost::ZERO,
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::Object {
            zone: TargetZone::Graveyard,
            kinds: 0,
            relation: -1,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        })),
        program: &[
            Instruction::IfTargetCardKinds {
                group: 0,
                kinds: 1,
                skip: 3,
            },
            Instruction::ExileAllTargets,
            Instruction::CreateTokens {
                token: Card::from_catalogue_id(5255),
                amount: 1,
                tapped: false,
            },
            Instruction::Skip(1),
            Instruction::ExileAllTargets,
        ],
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        sorcery: false,
        once_per_turn: false,
        cycling: false,
        exhaust: false,
    }],
    ..CardRules::EMPTY
};

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn copies(game: &Game, player: Player) -> Vec<ObjectView> {
    game.observe(player)
        .objects
        .into_iter()
        .filter(|object| object.is_token() && object.zone == Zone::Battlefield)
        .collect()
}

fn cast_random_copy_source(game: &mut Game, player: Player) -> CardId {
    let source = put(game, player, "Triple Triad", Zone::Hand);
    announce(game, source, &[]);
    pass_pair(game);
    assert_eq!(game.object_view(source).zone, Zone::Battlefield);
    assert_eq!(game.state.stack.len(), 1);
    assert!(game.state.stack[0].targets.is_empty());
    source
}

#[test]
fn one_random_copy_samples_exact_own_cards_and_replays_the_public_choice() {
    let _rules =
        fixture_rules::activate(&[(Card::from_name("Triple Triad").unwrap(), &RANDOM_FREE_COPY)]);
    for player in [Player::P0, Player::P1] {
        let opponent = player.other();
        let mut game = scenario(player);
        let cards = ["Opt", "Divination", "Lightning Strike", "Short Bow", "Opt"]
            .map(|name| put(&mut game, player, name, Zone::Graveyard));
        let foreign = put(&mut game, opponent, "Opt", Zone::Graveyard);
        let outsider = put(&mut game, player, "Opt", Zone::Exile);
        let private = put(&mut game, player, "Shock", Zone::Library);
        let source = cast_random_copy_source(&mut game, player);
        game.move_object(source, Zone::Exile);
        game.state.rng = Rng(7);
        act(&mut game, Action::Pass);
        let checkpoint = game.snapshot();
        let revision = game.revision();
        let index = game
            .legal_actions()
            .iter()
            .position(|action| *action == Action::Pass)
            .unwrap();
        let mut indexed = game.clone();
        let mut independent = game.clone();
        independent.state.rng = Rng(9);
        act(&mut game, Action::Pass);
        indexed.apply_index(opponent, revision, index).unwrap();
        act(&mut independent, Action::Pass);
        assert_eq!(game.snapshot(), indexed.snapshot());

        let seen = game.observe(opponent);
        let choice = seen.effect_choice.unwrap();
        let exiled = cards
            .into_iter()
            .filter(|&card| game.object_view(card).zone == Zone::Exile)
            .map(|card| game.object_ref(card))
            .collect::<Vec<_>>();
        assert_eq!(exiled.len(), 3);
        assert_eq!(choice.candidates, exiled);
        assert!(!choice.optional);
        assert_eq!(choice.required[player.index()], 1);
        assert_ne!(
            independent
                .observe(opponent)
                .effect_choice
                .unwrap()
                .candidates,
            exiled
        );
        assert_eq!(game.object_view(foreign).zone, Zone::Graveyard);
        assert!(!seen.objects.iter().any(|row| row.id == private));
        for rejected in [outsider, foreign] {
            let object = game.object_ref(rejected);
            reject(&mut game, Action::ChooseEffectObject { object });
        }
        reject(&mut game, Action::DeclineEffectPayment);
        indexed.restore(&checkpoint).unwrap();
        assert_eq!(
            indexed.apply_index(opponent, revision, index),
            Err(Error::StaleRevision)
        );
        act(&mut indexed, Action::Pass);
        assert_eq!(game.snapshot(), indexed.snapshot());

        let original = exiled[0];
        act(&mut game, Action::ChooseEffectObject { object: original });
        let offer = game.observe(player).resolution_free_casts.unwrap();
        let [copy] = offer.remaining.as_slice() else {
            panic!("exact copied object in exile");
        };
        let copy = *copy;
        assert_ne!(copy, original);
        assert_eq!(
            game.object_view(copy.card).card,
            game.object_view(original.card).card
        );
        assert_eq!(
            game.state.objects[copy.card as usize].copy_kind,
            CopyKind::Card
        );
        reject(
            &mut game,
            Action::CastExiledDuringResolution {
                object: original,
                face: CastFace::Normal,
            },
        );
        act(&mut game, Action::FinishResolutionCasts);
        assert_eq!(game.object_view(original.card).zone, Zone::Exile);
        assert_eq!(game.state.objects[copy.card as usize].zone, Zone::Outside);
        reject(
            &mut game,
            Action::CastExiledDuringResolution {
                object: copy,
                face: CastFace::Normal,
            },
        );
    }
}

#[test]
fn one_random_copy_retains_printed_additional_cost_and_ends_as_soon_as_cast_commits() {
    let _rules =
        fixture_rules::activate(&[(Card::from_name("Triple Triad").unwrap(), &RANDOM_FREE_COPY)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let answer = put(&mut game, player, "Demand Answers", Zone::Graveyard);
    let creature = put(&mut game, player, "Marketback Walker", Zone::Graveyard);
    let land = put(&mut game, player, "Forest", Zone::Graveyard);
    cast_random_copy_source(&mut game, player);
    game.state.players[player.index()].mana = [0; 6];
    let mut unaffordable = game.clone();
    let fuel = put(&mut game, player, "Short Bow", Zone::Battlefield);
    pass_pair(&mut unaffordable);
    assert_eq!(unaffordable.state.pending, Pending::Priority);
    assert!(unaffordable.observe(player).resolution_free_casts.is_none());
    assert_eq!(unaffordable.object_view(answer).zone, Zone::Exile);

    let rng = game.state.rng;
    pass_pair(&mut game);
    assert_eq!(game.state.rng, rng);
    assert!(game.observe(player).effect_choice.is_none());
    for card in [answer, creature, land] {
        assert_eq!(game.object_view(card).zone, Zone::Exile);
    }
    let offer = game.observe(player).resolution_free_casts.unwrap();
    let copy = offer.remaining[0];
    let fuel_ref = game.object_ref(fuel);
    act(
        &mut game,
        Action::CastExiledDuringResolution {
            object: copy,
            face: CastFace::Normal,
        },
    );
    act(&mut game, Action::ChooseAdditionalCost { object: fuel_ref });
    if matches!(game.state.pending, Pending::CastCosts { .. }) {
        choose(&mut game, |action| {
            matches!(action, Action::ChooseCastCost { .. })
        });
    }
    pay(&mut game);
    assert_eq!(game.object_view(fuel).zone, Zone::Graveyard);
    assert_eq!(game.state.pending, Pending::Priority);
    assert!(game.state.resolving.is_none());
    assert!(game.observe(player).resolution_free_casts.is_none());
    let receipt = game.state.stack.last().unwrap().cast.unwrap();
    assert_eq!(
        (receipt.origin, receipt.method, receipt.payment),
        (Zone::Exile, CastMethod::Free, [0; 6])
    );
    let hand_before = game.hand_count(player);
    settle(&mut game);
    assert_eq!(game.hand_count(player), hand_before + 2);
    assert_eq!(game.object_view(answer).zone, Zone::Exile);
    assert_eq!(game.state.objects[copy.card as usize].zone, Zone::Outside);
}

#[test]
fn one_random_copy_uses_actual_exile_and_casts_a_noncreature_permanent_copy() {
    struct Reset;
    impl Drop for Reset {
        fn drop(&mut self) {
            zone_replacements::TEST_REDIRECT_EXILE_TO_BATTLEFIELD.with(|rule| rule.set(None));
            zone_replacements::TEST_PREVENT_ZONE_MOVE.with(|rule| rule.set(None));
        }
    }
    let _reset = Reset;
    let _rules =
        fixture_rules::activate(&[(Card::from_name("Triple Triad").unwrap(), &RANDOM_FREE_COPY)]);
    let player = Player::P1;
    let mut game = scenario(player);
    let prevented = put(&mut game, player, "Opt", Zone::Graveyard);
    let redirected = put(&mut game, player, "Hedron Archive", Zone::Graveyard);
    let eligible = put(&mut game, player, "Short Bow", Zone::Graveyard);
    let missing = game.object_ref(prevented);
    let moved = game.object_ref(redirected);
    zone_replacements::TEST_PREVENT_ZONE_MOVE.with(|rule| rule.set(Some(missing)));
    zone_replacements::TEST_REDIRECT_EXILE_TO_BATTLEFIELD.with(|rule| rule.set(Some(moved)));
    game.state.zone_rules.get_or_insert_default();
    cast_random_copy_source(&mut game, player);
    pass_pair(&mut game);
    assert_eq!(game.object_view(prevented).zone, Zone::Graveyard);
    assert_eq!(game.object_view(redirected).zone, Zone::Battlefield);
    let offer = game.observe(player).resolution_free_casts.unwrap();
    let copy = offer.remaining[0];
    assert_eq!(game.object_view(eligible).zone, Zone::Exile);
    assert_eq!(
        game.object_view(copy.card).card,
        game.object_view(eligible).card
    );
    act(
        &mut game,
        Action::CastExiledDuringResolution {
            object: copy,
            face: CastFace::Normal,
        },
    );
    pay(&mut game);
    settle(&mut game);
    assert!(game.object_view(copy.card).is_token());
    assert_eq!(game.object_view(copy.card).zone, Zone::Battlefield);
    assert_eq!(game.object_view(eligible).zone, Zone::Exile);
}

#[test]
fn one_random_copy_reduction_requires_nine_own_graveyard_cards() {
    let _rules =
        fixture_rules::activate(&[(Card::from_name("Triple Triad").unwrap(), &RANDOM_FREE_COPY)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = put(&mut game, player, "Triple Triad", Zone::Hand);
    for _ in 0..8 {
        put(&mut game, player, "Forest", Zone::Graveyard);
    }
    put(&mut game, player.other(), "Forest", Zone::Graveyard);
    game.state.players[player.index()].mana = [0, 0, 0, 3, 0, 0];
    reject(&mut game, Action::AnnounceCast { card: source });
    put(&mut game, player, "Forest", Zone::Graveyard);
    announce(&mut game, source, &[]);
    let receipt = game.state.stack.last().unwrap().cast.unwrap();
    assert_eq!(receipt.payment, [0, 0, 0, 3, 0, 0]);
    settle(&mut game);
    assert_eq!(game.object_view(source).zone, Zone::Battlefield);
}

#[test]
fn a_graveyard_target_keeps_its_kind_when_the_exile_is_redirected_or_prevented() {
    struct Reset;
    impl Drop for Reset {
        fn drop(&mut self) {
            zone_replacements::TEST_PREVENT_ZONE_MOVE.with(|rule| rule.set(None));
            zone_replacements::TEST_REDIRECT_EXILE_TO_BATTLEFIELD.with(|rule| rule.set(None));
        }
    }

    let _rules = fixture_rules::activate(&[(Card::HillGiant, &EXILE_CARD_CHECK_KIND)]);
    let player = Player::P0;
    let mut start = scenario(player);
    let source = put(&mut start, player, "Hill Giant", Zone::Battlefield);
    let bear = put(&mut start, player.other(), "Grizzly Bears", Zone::Graveyard);
    let land = put(&mut start, player, "Forest", Zone::Graveyard);

    let activate = |game: &mut Game, target| {
        act(
            game,
            Action::AnnounceActivate {
                card: source,
                ability: 0,
                counter_payment: Counters::default(),
            },
        );
        act(
            game,
            Action::ChooseTarget {
                target: Target::Card(target),
            },
        );
        if matches!(game.state.pending, Pending::PayCosts { .. }) {
            pay(game);
        }
        assert_eq!(game.state.stack.len(), 1);
    };

    let mut noncreature = start.clone();
    activate(&mut noncreature, land);
    pass_pair(&mut noncreature);
    assert_eq!(noncreature.object_view(land).zone, Zone::Exile);
    assert!(copies(&noncreature, player).is_empty());

    activate(&mut start, bear);
    let expected = start.object_ref(bear);
    let mut stale = start.clone();
    stale.move_object(bear, Zone::Exile);
    stale.move_object(bear, Zone::Graveyard);
    assert_ne!(stale.object_ref(bear), expected);
    pass_pair(&mut stale);
    assert_eq!(stale.object_view(bear).zone, Zone::Graveyard);
    assert!(copies(&stale, player).is_empty());

    for destination in [Zone::Exile, Zone::Battlefield, Zone::Graveyard] {
        let _reset = Reset;
        let mut game = start.clone();
        match destination {
            Zone::Battlefield => {
                zone_replacements::TEST_REDIRECT_EXILE_TO_BATTLEFIELD
                    .with(|rule| rule.set(Some(expected)));
            }
            Zone::Graveyard => {
                zone_replacements::TEST_PREVENT_ZONE_MOVE.with(|rule| rule.set(Some(expected)));
            }
            Zone::Exile => (),
            _ => unreachable!(),
        }
        game.state.zone_rules.get_or_insert_default();
        act(&mut game, Action::Pass);
        let saved = game.snapshot();
        let index = game
            .legal_actions()
            .iter()
            .position(|action| *action == Action::Pass)
            .unwrap();
        let mut indexed = game.clone();
        indexed
            .apply_index(player.other(), game.revision(), index)
            .unwrap();
        act(&mut game, Action::Pass);
        assert_eq!(game.snapshot(), indexed.snapshot());
        indexed.restore(&saved).unwrap();
        assert_eq!(indexed.snapshot(), saved);
        assert_eq!(game.object_view(bear).zone, destination);
        assert_eq!(game.object_view(land).zone, Zone::Graveyard);
        let tokens = copies(&game, player);
        assert_eq!(tokens.len(), 1);
        assert_eq!(tokens[0].controller, player);
    }
}

#[test]
fn attack_copy_repeats_through_an_owned_land_entry_then_stacks_triggers_in_apnap_order() {
    let landfall = Card::from_name("Llanowar Elves").unwrap();
    let opponent_watcher = Card::from_name("Goblin Piker").unwrap();
    let _rules = fixture_rules::activate(&[
        (Card::HillGiant, &RANDOM_COPY),
        (landfall, &LANDFALL),
        (Card::GrizzlyBears, &ENTERING_CREATURE),
        (opponent_watcher, &OPPOSING_ENTRY),
    ]);
    let player = Player::P1;
    let mut game = scenario(player);
    let forest = put(&mut game, player, "Forest", Zone::Graveyard);
    let market = put(&mut game, player, "Night Market", Zone::Graveyard);
    let unchosen = put(&mut game, player, "Bear Cub", Zone::Graveyard);
    let copied = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    game.set_counters(copied, Counters::of(CounterKind::PlusOne, 6));
    game.move_object(copied, Zone::Graveyard);
    let instant = put(&mut game, player, "Opt", Zone::Graveyard);
    let foreign = put(&mut game, player.other(), "Mountain", Zone::Graveyard);
    let source = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    spawn(&mut game, player, landfall, Zone::Battlefield);
    spawn(
        &mut game,
        player.other(),
        opponent_watcher,
        Zone::Battlefield,
    );
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    game.state.rng = Rng(3);
    let mut expected_rng = game.state.rng;
    assert_eq!(
        [
            expected_rng.below(4),
            expected_rng.below(3),
            expected_rng.below(2)
        ],
        [1, 0, 1]
    );
    act(&mut game, Action::Attack { card: source });
    act(&mut game, Action::FinishAttackers);
    assert_eq!(game.state.stack.len(), 1);
    pass_pair(&mut game);

    assert_eq!(game.state.pending, Pending::EntryValue { player });
    assert_eq!(game.object_view(market).zone, Zone::Exile);
    assert_eq!(game.object_view(forest).zone, Zone::Graveyard);
    assert!(copies(&game, player).is_empty());
    assert!(game.state.resolving.is_some());
    assert!(!game.legal_actions().contains(&Action::Pass));

    let color = |color| Action::ChooseEntryValue {
        value: EntryChoiceValue::Color(color),
    };
    let action = color(ChoiceColor::Blue);
    let saved = game.snapshot();
    let revision = game.revision();
    let index = game
        .legal_actions()
        .iter()
        .position(|a| *a == action)
        .unwrap();
    let mut indexed = game.clone();
    indexed.apply_index(player, revision, index).unwrap();
    act(&mut game, action);
    assert_eq!(game.snapshot(), indexed.snapshot());
    indexed.restore(&saved).unwrap();
    assert_eq!(
        indexed.apply_index(player, revision, index),
        Err(Error::StaleRevision)
    );
    act(&mut indexed, color(ChoiceColor::Green));

    for (branch, chosen) in [(&game, ChoiceColor::Blue), (&indexed, ChoiceColor::Green)] {
        assert_eq!(branch.state.rng, expected_rng);
        assert!(branch.state.resolving.is_none());
        assert_eq!(branch.state.pending, Pending::OrderTriggers { player });
        for card in [market, forest, copied] {
            assert_eq!(branch.object_view(card).zone, Zone::Exile);
        }
        for card in [unchosen, instant, foreign] {
            assert_eq!(branch.object_view(card).zone, Zone::Graveyard);
        }
        let tokens = copies(branch, player);
        assert_eq!(tokens.len(), 3);
        assert!(
            tokens
                .iter()
                .all(|token| token.tapped && token.controller == player)
        );
        assert!(tokens.iter().any(|token| {
            token.card == branch.object_view(market).card
                && token.entry_choice == Some(EntryChoiceValue::Color(chosen))
        }));
        assert!(tokens.iter().any(|token| {
            token.card == Card::GrizzlyBears && token.power == 3 && token.toughness == 3
        }));
        assert_eq!(branch.state.attackers.len(), 1);
        assert_eq!(branch.state.attackers[0].card, source);
    }

    for _ in 0..2 {
        assert_eq!(game.actor(), Some(player));
        choose(&mut game, |action| {
            matches!(action, Action::PutTrigger { .. })
        });
    }
    assert_eq!(game.state.stack.len(), 4);
    assert_eq!(game.state.stack.last().unwrap().controller, player.other());
    pass_pair(&mut game);
    assert_eq!(game.state.players[player.other().index()].life, 27);
    assert_eq!(game.state.players[player.index()].life, 20);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, 25);
}

#[test]
fn entering_copy_exhausts_an_all_land_pool_and_ignores_an_empty_permanent_pool() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &RANDOM_COPY)]);
    let player = Player::P0;
    for count in [0, 3] {
        let mut game = scenario(player);
        let instant = put(&mut game, player, "Opt", Zone::Graveyard);
        let lands = (0..count)
            .map(|_| put(&mut game, player, "Forest", Zone::Graveyard))
            .collect::<Vec<_>>();
        put(&mut game, player, "Doubling Season", Zone::Battlefield);
        let source = put(&mut game, player, "Hill Giant", Zone::Hand);
        let mut expected_rng = game.state.rng;
        for remaining in (2..=count).rev() {
            expected_rng.below(remaining);
        }
        cast(&mut game, source, None);
        settle(&mut game);
        assert_eq!(game.state.rng, expected_rng);
        assert_eq!(game.object_view(instant).zone, Zone::Graveyard);
        assert!(
            lands
                .into_iter()
                .all(|land| game.object_view(land).zone == Zone::Exile)
        );
        let tokens = copies(&game, player);
        assert_eq!(tokens.len(), (2 * count) as usize);
        assert!(
            tokens
                .iter()
                .all(|token| token.tapped && token.card == Card::Forest)
        );
    }
}

#[test]
fn a_prevented_or_redirected_random_land_exile_stops_and_replays_the_same_sample() {
    struct Reset;
    impl Drop for Reset {
        fn drop(&mut self) {
            zone_replacements::TEST_PREVENT_ZONE_MOVE.with(|rule| rule.set(None));
            zone_replacements::TEST_REDIRECT_EXILE_TO_BATTLEFIELD.with(|rule| rule.set(None));
        }
    }
    let _reset = Reset;
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &RANDOM_COPY)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let land = put(&mut game, player, "Forest", Zone::Graveyard);
    let creature = put(&mut game, player, "Grizzly Bears", Zone::Graveyard);
    let source = put(&mut game, player, "Hill Giant", Zone::Hand);
    cast(&mut game, source, None);
    pass_pair(&mut game);
    game.state.rng = Rng(2);
    game.state.zone_rules.get_or_insert_default();
    let land_ref = game.object_ref(land);
    zone_replacements::TEST_PREVENT_ZONE_MOVE.with(|rule| rule.set(Some(land_ref)));
    zone_replacements::TEST_REDIRECT_EXILE_TO_BATTLEFIELD.with(|rule| rule.set(Some(land_ref)));
    let mut expected_rng = game.state.rng;
    assert_eq!(expected_rng.below(2), 0);
    pass_pair(&mut game);
    assert_eq!(game.state.pending, Pending::ZoneReplacement { player });
    assert_eq!(game.object_ref(land), land_ref);

    let prevent = Action::ChooseZoneReplacement {
        effect: ZoneReplacementKind::Prevent,
    };
    let saved = game.snapshot();
    let revision = game.revision();
    let index = game
        .legal_actions()
        .iter()
        .position(|a| *a == prevent)
        .unwrap();
    let mut indexed = game.clone();
    indexed.apply_index(player, revision, index).unwrap();
    act(&mut game, prevent);
    assert_eq!(game.snapshot(), indexed.snapshot());
    assert_eq!(game.object_ref(land), land_ref);

    indexed.restore(&saved).unwrap();
    assert_eq!(
        indexed.apply_index(player, revision, index),
        Err(Error::StaleRevision)
    );
    act(
        &mut indexed,
        Action::ChooseZoneReplacement {
            effect: ZoneReplacementKind::Battlefield,
        },
    );
    assert_eq!(indexed.object_view(land).zone, Zone::Battlefield);
    for branch in [&game, &indexed] {
        assert_eq!(branch.object_view(creature).zone, Zone::Graveyard);
        assert_eq!(branch.state.rng, expected_rng);
        assert!(branch.state.resolving.is_none());
        assert!(copies(branch, player).is_empty());
    }
}
