//! Played checks for the discard replacement and exact Madness cast.
use crate::support::*;
use rustmage as _;
use rustmage_core::{
    cards::{authored::CardRules, *},
    engine::*,
};

const VARIABLE_MADNESS: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::DamagePlayers(
            PlayerSet::Opponent,
            AmountValue::ChosenX,
        )],
    ),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Madness,
        &[Instruction::OfferMadnessCastWithX(ManaCost::RED)],
    )],
    ..CardRules::EMPTY
};

const DIVIDED_MADNESS: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::up_to(usize::MAX, TargetRule::Any)),
        &[Instruction::DamageDivided {
            total: AmountValue::MadnessXOr(2),
            remember_creatures: false,
        }],
    ),
    ..VARIABLE_MADNESS
};

const VAMPIRE_PROVIDER: &str = "Vampire Noble";
const FALKENRATH_GRANT: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::GrantMadnessToOwnedVampireCreatures],
    }],
    ..CardRules::EMPTY
};

const DISCARD_HAND: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::discard_hand(PlayerSet::Controller)],
    ),
    ..CardRules::EMPTY
};

const MOVE_EXILE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::ChooseObjects {
            kind: EffectChoiceKind::MoveFaceUpExileToGraveyard { owner: Player::P0 },
            players: PlayerSet::Controller,
            filter: SacrificeFilter::ANY,
            amount: AmountValue::Fixed(1),
            optional_skip: None,
        }],
    ),
    ..CardRules::EMPTY
};

fn activate_dragoon_and_select(game: &mut Game, player: Player, card: CardId) -> ObjectRef {
    let outlet = put(game, player, "Olivia's Dragoon", Zone::Battlefield);
    act(
        game,
        Action::AnnounceActivate {
            card: outlet,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    let object = game.object_ref(card);
    act(game, Action::ChooseAdditionalCost { object });
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
    object
}

fn discard_to_dragoon(game: &mut Game, player: Player, card: CardId) {
    let object = activate_dragoon_and_select(game, player, card);
    assert_eq!(game.object_view(card).zone, Zone::Exile);
    assert_ne!(game.object_ref(card), object);
}

#[test]
fn printed_and_granted_madness_choose_exact_distinct_prices_before_exile() {
    let definition = Card::from_name(VAMPIRE_PROVIDER).unwrap();
    let _rules = fixture_rules::activate(&[(definition, &FALKENRATH_GRANT)]);
    for player in [Player::P0, Player::P1] {
        for granted in [false, true] {
            let mut game = scenario(player);
            let other = player.other();
            let provider = spawn(&mut game, player, definition, Zone::Battlefield);
            let twins = put(&mut game, player, "Twins of Maurer Estate", Zone::Hand);
            let hand = activate_dragoon_and_select(&mut game, player, twins);
            let observation = game.observe(player);
            let offer = observation
                .zone_replacement_choice
                .expect("printed and granted Madness must compete before exile");
            assert_eq!(offer.owner, player);
            assert_eq!(offer.card, Card::from_name("Twins of Maurer Estate"));
            assert!(game.observe(other).zone_replacement_choice.is_none());
            assert_eq!(game.object_ref(twins), hand);
            let routes = game
                .legal_actions()
                .into_iter()
                .filter_map(|action| match action {
                    Action::ChooseZoneReplacement { effect } => Some(effect),
                    _ => None,
                })
                .collect::<Vec<_>>();
            assert_eq!(
                routes,
                [
                    ZoneReplacementKind::Madness,
                    ZoneReplacementKind::MadnessForPrintedMana
                ]
            );
            let effect = if granted {
                ZoneReplacementKind::MadnessForPrintedMana
            } else {
                ZoneReplacementKind::Madness
            };
            act(&mut game, Action::ChooseZoneReplacement { effect });
            assert_eq!(game.object_view(twins).zone, Zone::Exile);
            let exile = game.object_ref(twins);
            assert_ne!(exile, hand);

            let removal = put(&mut game, player, "Shock", Zone::Hand);
            cast(&mut game, removal, Some(Target::Card(provider)));
            act(&mut game, Action::Pass);
            act(&mut game, Action::Pass);
            assert_eq!(game.object_view(provider).zone, Zone::Graveyard);
            act(&mut game, Action::Pass);
            act(&mut game, Action::Pass);
            reject(
                &mut game,
                Action::CastExiledDuringResolution {
                    object: hand,
                    face: CastFace::Normal,
                },
            );
            act(
                &mut game,
                Action::CastExiledDuringResolution {
                    object: exile,
                    face: CastFace::Normal,
                },
            );
            let native_payment = [0, 0, 1, 0, 0, 2];
            let granted_payment = [0, 0, 1, 0, 0, 4];
            if granted {
                reject(
                    &mut game,
                    Action::PayCosts {
                        payment: native_payment,
                    },
                );
            }
            act(
                &mut game,
                Action::PayCosts {
                    payment: if granted {
                        granted_payment
                    } else {
                        native_payment
                    },
                },
            );
            if game
                .legal_actions()
                .contains(&Action::FinishResolutionCasts)
            {
                act(&mut game, Action::FinishResolutionCasts);
            }
            let spell = game.state.stack.last().unwrap();
            assert_eq!(spell.cast.unwrap().method, CastMethod::Madness);
            assert_eq!(spell.mana_value(), 5);
            settle(&mut game);
            assert_eq!(game.object_view(twins).zone, Zone::Battlefield);
        }
    }
}

#[test]
fn granted_madness_provider_visits_scale_with_board_and_hand_independently() {
    let provider = Card::from_name(VAMPIRE_PROVIDER).unwrap();
    let _rules = fixture_rules::activate(&[
        (provider, &FALKENRATH_GRANT),
        (Card::Divination, &DISCARD_HAND),
    ]);
    let player = Player::P0;
    for board_width in [12, 48] {
        for hand_width in [4, 40] {
            let mut game = scenario(player);
            for _ in 0..board_width {
                put(&mut game, player, "Anointed Procession", Zone::Battlefield);
            }
            spawn(&mut game, player.other(), provider, Zone::Battlefield);
            spawn(&mut game, player, provider, Zone::Battlefield);
            let hand: Vec<_> = (0..hand_width)
                .map(|_| put(&mut game, player, "Vampire Neonate", Zone::Hand))
                .collect();
            let shapeshifter = put(&mut game, player, "Changeling Outcast", Zone::Hand);
            let kindred = put(&mut game, player, "Nameless Inversion", Zone::Hand);
            let spell = spawn(&mut game, player, Card::Divination, Zone::Hand);
            cast(&mut game, spell, None);
            act(&mut game, Action::Pass);
            act(&mut game, Action::Pass);
            assert!(matches!(game.state.pending, Pending::EffectDiscard { .. }));
            Game::take_granted_madness_provider_rows();
            Game::take_hand_graveyard_provider_rows();
            for &card in hand.iter().chain(&[shapeshifter, kindred]) {
                act(&mut game, Action::Discard { card });
            }
            let visited = Game::take_granted_madness_provider_rows();
            assert_eq!(visited, board_width + 2);
            assert_eq!(Game::take_hand_graveyard_provider_rows(), board_width + 2);
            assert!(
                hand.iter()
                    .chain(&[shapeshifter])
                    .all(|&card| game.object_view(card).zone == Zone::Exile)
            );
            assert_eq!(game.object_view(kindred).zone, Zone::Graveyard);
            assert_eq!(game.state.ordering_triggers.len(), hand_width + 1);
            assert!(
                game.state
                    .ordering_triggers
                    .iter()
                    .all(|trigger| trigger.kind == StackKind::GrantedMadness)
            );
        }
    }
}

#[test]
fn granted_madness_preserves_the_exact_exile_across_decline_counter_and_reentry() {
    let player = Player::P0;
    let provider = Card::from_name(VAMPIRE_PROVIDER).unwrap();
    let _rules = fixture_rules::activate(&[
        (provider, &FALKENRATH_GRANT),
        (Card::from_name("Opt").unwrap(), &MOVE_EXILE),
    ]);
    let mut game = scenario(player);
    spawn(&mut game, player, provider, Zone::Battlefield);
    let vampire = put(&mut game, player, "Vampire Neonate", Zone::Hand);
    discard_to_dragoon(&mut game, player, vampire);
    let exile = game.object_ref(vampire);
    let trigger = game.state.stack.last().unwrap();
    assert_eq!(trigger.kind, StackKind::GrantedMadness);
    let trigger_target = Target::Stack(trigger.id);

    let mut decline = game.clone();
    act(&mut decline, Action::Pass);
    act(&mut decline, Action::Pass);
    act(&mut decline, Action::FinishResolutionCasts);
    assert_eq!(decline.object_view(vampire).zone, Zone::Graveyard);

    let mut counter = game.clone();
    let disallow = put(&mut counter, player, "Disallow", Zone::Hand);
    cast(&mut counter, disallow, Some(trigger_target));
    act(&mut counter, Action::Pass);
    act(&mut counter, Action::Pass);
    assert_eq!(counter.object_view(vampire).zone, Zone::Exile);
    assert_eq!(counter.object_ref(vampire), exile);
    assert!(
        counter
            .state
            .stack
            .iter()
            .all(|packet| packet.kind != StackKind::GrantedMadness)
    );

    let mover = put(&mut game, player, "Opt", Zone::Hand);
    cast(&mut game, mover, None);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    act(&mut game, Action::ChooseEffectObject { object: exile });
    assert_eq!(game.object_view(vampire).zone, Zone::Graveyard);
    let cremate = put(&mut game, player, "Cremate", Zone::Hand);
    cast(&mut game, cremate, Some(Target::Card(vampire)));
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    let new_exile = game.object_ref(vampire);
    assert_ne!(new_exile, exile);
    assert_eq!(game.object_view(vampire).zone, Zone::Exile);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert!(game.state.resolving.is_none());
    assert_eq!(game.object_view(vampire).zone, Zone::Exile);
    assert_eq!(game.object_ref(vampire), new_exile);
}

#[test]
fn granted_madness_keeps_printed_cost_separate_from_the_adventure_face() {
    let player = Player::P0;
    let provider = Card::from_name(VAMPIRE_PROVIDER).unwrap();
    let _rules = fixture_rules::activate(&[(provider, &FALKENRATH_GRANT)]);
    let mut game = scenario(player);
    spawn(&mut game, player, provider, Zone::Battlefield);
    put(&mut game, player, "Maskwood Nexus", Zone::Battlefield);
    let adventurer = put(&mut game, player, "Lovestruck Beast", Zone::Hand);
    discard_to_dragoon(&mut game, player, adventurer);
    let object = game.object_ref(adventurer);
    let payment = [0, 0, 0, 0, 1, 2];
    game.state.players[player.index()].mana = payment;
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    let option = |face| Action::CastExiledDuringResolution { object, face };
    assert!(game.legal_actions().contains(&option(CastFace::Normal)));
    reject(&mut game, option(CastFace::Back));
    act(&mut game, option(CastFace::Adventure));
    reject(
        &mut game,
        Action::PayCosts {
            payment: [0, 0, 0, 0, 1, 0],
        },
    );
    act(&mut game, Action::PayCosts { payment });
    if game
        .legal_actions()
        .contains(&Action::FinishResolutionCasts)
    {
        act(&mut game, Action::FinishResolutionCasts);
    }
    let spell = game.state.stack.last().unwrap();
    let cast = spell.cast.unwrap();
    assert_eq!(cast.face, CastFace::Adventure);
    assert_eq!(cast.method, CastMethod::Madness);
    assert_eq!(spell.mana_value(), 1);
    settle(&mut game);
    assert_eq!(game.object_view(adventurer).zone, Zone::Exile);
    assert_eq!(game.controlled_token_ids(player).count(), 1);
}

#[test]
fn granted_madness_funds_hybrid_and_printed_x_from_the_selected_route() {
    let player = Player::P0;
    let provider = Card::from_name(VAMPIRE_PROVIDER).unwrap();
    let _rules = fixture_rules::activate(&[(provider, &FALKENRATH_GRANT)]);
    for (name, price, printed_x, expected_value) in [
        ("Judge's Familiar", [0, 1, 0, 0, 0, 0], None, 1),
        ("Stonecoil Serpent", [0, 0, 0, 0, 0, 3], Some(3), 3),
    ] {
        let mut game = scenario(player);
        spawn(&mut game, player, provider, Zone::Battlefield);
        put(&mut game, player, "Maskwood Nexus", Zone::Battlefield);
        let card = put(&mut game, player, name, Zone::Hand);
        discard_to_dragoon(&mut game, player, card);
        let object = game.object_ref(card);
        game.state.players[player.index()].mana = price;
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        act(
            &mut game,
            Action::CastExiledDuringResolution {
                object,
                face: CastFace::Normal,
            },
        );
        if let Some(value) = printed_x {
            reject(&mut game, Action::ChooseX { value: value + 1 });
            act(&mut game, Action::ChooseX { value });
        } else if matches!(game.state.pending, Pending::SpellCost { .. }) {
            choose(&mut game, |action| {
                matches!(action, Action::ChooseSpellCost { .. })
            });
        }
        act(&mut game, Action::PayCosts { payment: price });
        if game
            .legal_actions()
            .contains(&Action::FinishResolutionCasts)
        {
            act(&mut game, Action::FinishResolutionCasts);
        }
        let spell = game.state.stack.last().unwrap();
        assert_eq!(spell.cast.unwrap().method, CastMethod::Madness);
        assert_eq!(spell.x, printed_x);
        assert_eq!(spell.mana_value(), expected_value);
        assert_eq!(game.state.players[player.index()].mana, [0; 6]);
        settle(&mut game);
        assert_eq!(game.object_view(card).zone, Zone::Battlefield);
    }
}

#[test]
fn variable_madness_uses_paid_x_with_fixed_printed_mana_value() {
    let definition = Card::from_name("Fiery Temper").unwrap();
    let _rules = fixture_rules::activate(&[(definition, &VARIABLE_MADNESS)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let card = spawn(&mut game, player, definition, Zone::Hand);
        discard_to_dragoon(&mut game, player, card);
        let offered_payment = [0, 0, 0, 1, 0, 3];
        game.state.players[player.index()].mana = offered_payment;
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        let exile = game.object_ref(card);
        act(
            &mut game,
            Action::CastExiledDuringResolution {
                object: exile,
                face: CastFace::Normal,
            },
        );

        let choice = game
            .observe(player)
            .x_choice
            .expect("a paid variable Madness cost must reach a real X choice");
        assert_eq!(choice.card, game.object_ref(card));
        assert_ne!(choice.card, exile);
        assert!(choice.contains(0));
        assert!(choice.contains(3));
        assert!(!choice.contains(4));
        assert!(game.observe(player.other()).x_choice.is_none());
        reject(&mut game, Action::ChooseX { value: 4 });
        act(&mut game, Action::ChooseX { value: 2 });
        reject(
            &mut game,
            Action::PayCosts {
                payment: [0, 0, 0, 1, 0, 0],
            },
        );
        act(
            &mut game,
            Action::PayCosts {
                payment: [0, 0, 0, 1, 0, 2],
            },
        );
        if game
            .legal_actions()
            .contains(&Action::FinishResolutionCasts)
        {
            act(&mut game, Action::FinishResolutionCasts);
        }
        let spell = game.state.stack.last().unwrap();
        assert_eq!(spell.cast.unwrap().method, CastMethod::Madness);
        assert_eq!(spell.x, Some(2));
        assert_eq!(spell.mana_value(), definition.fixed_mana_value());
        assert_eq!(game.state.players[player.index()].mana, [0, 0, 0, 0, 0, 1]);
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        assert_eq!(game.state.players[player.other().index()].life, 18);
    }
}

#[test]
fn madness_division_freezes_paid_x_or_the_normal_amount() {
    let definition = Card::from_name("Fiery Temper").unwrap();
    let _rules = fixture_rules::activate(&[(definition, &DIVIDED_MADNESS)]);
    let player = Player::P0;
    let opponent = player.other();
    for (madness, expected) in [(None, 2), (Some(0), 0), (Some(3), 3)] {
        let mut game = scenario(player);
        let card = spawn(&mut game, player, definition, Zone::Hand);
        if let Some(value) = madness {
            discard_to_dragoon(&mut game, player, card);
            act(&mut game, Action::Pass);
            act(&mut game, Action::Pass);
            let object = game.object_ref(card);
            act(
                &mut game,
                Action::CastExiledDuringResolution {
                    object,
                    face: CastFace::Normal,
                },
            );
            act(&mut game, Action::ChooseX { value });
        } else {
            act(&mut game, Action::AnnounceCast { card });
        }
        let target = Action::ChooseTarget {
            target: Target::Player(opponent),
        };
        if expected == 0 {
            reject(&mut game, target);
        } else {
            act(&mut game, target);
            if game.legal_actions().contains(&Action::FinishTargets) {
                act(&mut game, Action::FinishTargets);
            }
            if game
                .legal_actions()
                .contains(&Action::AllocateTargetAmount { amount: expected })
            {
                act(&mut game, Action::AllocateTargetAmount { amount: expected });
            }
        }
        pay(&mut game);
        if game
            .legal_actions()
            .contains(&Action::FinishResolutionCasts)
        {
            act(&mut game, Action::FinishResolutionCasts);
        }
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        assert_eq!(
            game.state.players[opponent.index()].life,
            20 - i128::from(expected)
        );
    }
}
