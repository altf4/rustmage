//! Shared rules exercised by the green and multicolor Origins cards.
use crate::support::*;
use rustmage_core::{cards::authored::CardRules, cards::*, engine::*};

fn passes(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn clear_library(game: &mut Game, player: Player) {
    let original = game.state.players[player.index()].library.clone();
    for &card in &original {
        game.move_object(card, Zone::Exile);
    }
}

fn target(card: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(card),
    }
}

#[test]
fn a_color_targeting_restriction_can_apply_to_either_controllers_spells_and_abilities() {
    const PROTECTED: CardRules = CardRules {
        effect: Effect::Creature(5, 5),
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[
                StaticAbilityFragment::CannotBeTargetedBySourcesWithoutColor(ChoiceColor::Green),
            ],
        }],
        ..CardRules::EMPTY
    };
    const TAP: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        activated: &[ActivatedAbility::battlefield(
            ActivationCost::ZERO,
            TargetPlan::Single(TargetSpec::one(TargetRule::CREATURE)),
            &[Instruction::Tap(Subject::Targets)],
        )],
        ..CardRules::EMPTY
    };
    let _rules =
        fixture_rules::activate(&[(Card::HillGiant, &PROTECTED), (Card::GrizzlyBears, &TAP)]);
    let red = 1 << ChoiceColor::Red.index();
    for same_controller in [true, false] {
        let player = Player::P0;
        let defender = if same_controller {
            player
        } else {
            player.other()
        };
        let mut game = scenario(player);
        let protected = put(&mut game, defender, "Hill Giant", Zone::Battlefield);
        let source = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        let shock = put(&mut game, player, "Shock", Zone::Hand);
        let growth = put(&mut game, player, "Giant Growth", Zone::Hand);

        let mut nongreen_spell = game.clone();
        act(&mut nongreen_spell, Action::AnnounceCast { card: shock });
        reject(&mut nongreen_spell, target(protected));
        act(&mut nongreen_spell, target(source));

        let mut green_spell = game.clone();
        cast(&mut green_spell, growth, Some(Target::Card(protected)));
        settle(&mut green_spell);
        assert_eq!(stats(&green_spell, protected), (8, 8));

        let activate = Action::AnnounceActivate {
            card: source,
            ability: 0,
            counter_payment: Counters::default(),
        };
        let mut nongreen_ability = game.clone();
        nongreen_ability.set_color_effects(&[source], red, AnimationDuration::Permanent);
        act(&mut nongreen_ability, activate.clone());
        reject(&mut nongreen_ability, target(protected));

        act(&mut game, activate);
        act(&mut game, target(protected));
        if matches!(game.state.pending, Pending::PayCosts { .. }) {
            pay(&mut game);
        }
        let mut loses_green = game.clone();
        loses_green.set_color_effects(&[source], red, AnimationDuration::Permanent);
        loses_green.move_object(source, Zone::Graveyard);
        settle(&mut loses_green);
        assert!(!loses_green.object_view(protected).tapped);

        game.move_object(source, Zone::Graveyard);
        settle(&mut game);
        assert!(game.object_view(protected).tapped);
    }
}

#[test]
fn a_private_tutor_can_exclude_legendary_cards_without_narrowing_green_or_mana_value_by_itself() {
    const FILTER: SearchFilter = SearchFilter::AllOf(&[
        SearchFilter::Creature,
        SearchFilter::Nonlegendary,
        SearchFilter::ColorsAtMostManaValue {
            colors: colors::GREEN,
            maximum: 3,
        },
    ]);
    const TUTOR: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[Instruction::search(SearchSpec::to_battlefield(
                FILTER, 1, false,
            ))],
        ),
        ..CardRules::EMPTY
    };
    let named = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(named, &TUTOR)]);
    let player = Player::P1;
    let mut game = scenario(player);
    let [elf, x_creature, legendary, pricey, wrong_color, wrong_kind] = [
        "Llanowar Elves",
        "Wildwood Scourge",
        "Kinnan, Bonder Prodigy",
        "Colossal Dreadmaw",
        "Goblin Piker",
        "Giant Growth",
    ]
    .map(|name| put(&mut game, player, name, Zone::Library));
    let tutor = spawn(&mut game, player, named, Zone::Hand);
    cast(&mut game, tutor, None);
    passes(&mut game);

    assert!(game.observe(player).search_choice.is_some());
    assert!(game.observe(player.other()).search_choice.is_none());
    assert!(
        game.legal_actions()
            .contains(&Action::ChooseSearch { card: x_creature })
    );
    for card in [legendary, pricey, wrong_color, wrong_kind] {
        reject(&mut game, Action::ChooseSearch { card });
    }
    act(&mut game, Action::ChooseSearch { card: elf });
    act(&mut game, Action::FinishSearch);
    settle(&mut game);
    assert_eq!(game.object_view(elf).zone, Zone::Battlefield);
    assert!(!game.object_view(elf).tapped);
    assert_eq!(game.object_view(legendary).zone, Zone::Library);
}

#[test]
fn the_revealed_top_land_enters_and_the_nonland_goes_to_hand_without_a_draw() {
    const REVEAL: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[Instruction::RevealTopLandToBattlefieldElseHand],
        ),
        ..CardRules::EMPTY
    };
    let spell = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(spell, &REVEAL)]);
    let player = Player::P1;
    for top in [
        Some("Forest"),
        Some("Bala Ged Recovery // Bala Ged Sanctuary"),
        None,
    ] {
        let mut game = scenario(player);
        clear_library(&mut game, player);
        let card = top.map(|name| put(&mut game, player, name, Zone::Library));
        let source = spawn(&mut game, player, spell, Zone::Hand);
        cast(&mut game, source, None);
        settle(&mut game);

        assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 0);
        let public = game.observe(player.other());
        if let Some(card) = card {
            let object = game.object_view(card);
            let land = object.card == Card::Forest;
            assert_eq!(
                object.zone,
                if land { Zone::Battlefield } else { Zone::Hand }
            );
            assert!(!object.tapped);
            assert!(public.zone_reveals.iter().any(|event| {
                event.card == object.card && event.owner == player && event.from == Zone::Library
            }));
            assert_eq!(public.known_hand.contains(&game.object_ref(card)), !land);
        } else {
            assert!(public.zone_reveals.is_empty());
        }
    }
}

#[test]
fn creature_stats_come_from_the_exact_public_card_after_scry_before_drawing() {
    const SCRY_THEN_REVEAL: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[
                Instruction::scry(3),
                Instruction::RevealTopRememberCreatureStats,
                Instruction::Draw(PlayerSet::Controller, AmountValue::RevealedCreaturePower),
                Instruction::GainLife(
                    PlayerSet::Controller,
                    AmountValue::RevealedCreatureToughness,
                ),
            ],
        ),
        ..CardRules::EMPTY
    };
    let spell = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(spell, &SCRY_THEN_REVEAL)]);
    let player = Player::P0;
    for (name, drawn, life) in [
        ("Cultivator Colossus", 3, 23),
        ("Ornithopter", 0, 22),
        ("Forest", 0, 20),
    ] {
        let mut game = scenario(player);
        clear_library(&mut game, player);
        for _ in 0..3 {
            put(&mut game, player, "Forest", Zone::Battlefield);
        }
        let bottom = put(&mut game, player, "Mountain", Zone::Library);
        let chosen = put(&mut game, player, name, Zone::Library);
        let first = put(&mut game, player, "Island", Zone::Library);
        let source = spawn(&mut game, player, spell, Zone::Hand);
        cast(&mut game, source, None);
        passes(&mut game);
        assert!(game.observe(player.other()).zone_reveals.is_empty());
        for (card, destination) in [
            (chosen, LibraryDestination::Top),
            (first, LibraryDestination::Bottom),
            (bottom, LibraryDestination::Bottom),
        ] {
            act(&mut game, Action::ArrangeLibrary { card, destination });
        }
        settle(&mut game);

        let public = game.observe(player.other());
        assert_eq!(public.zone_reveals.len(), 1);
        assert_eq!(public.zone_reveals[0].card, game.object_view(chosen).card);
        assert_eq!(
            game.state.players[player.index()].cards_drawn_this_turn,
            drawn
        );
        assert_eq!(game.state.players[player.index()].life, life);
        if drawn == 0 {
            assert_eq!(
                game.state.players[player.index()].library.last(),
                Some(&chosen)
            );
        } else {
            assert!(
                [bottom, chosen, first]
                    .into_iter()
                    .all(|card| game.object_view(card).zone == Zone::Hand)
            );
        }
    }
}

#[test]
fn the_revealed_land_batch_untaps_only_actual_entrants_with_two_graveyard_spells() {
    const REVEAL_LANDS: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[
                Instruction::RevealTopLandsToBattlefieldTapped(AmountValue::ChosenX),
                Instruction::If {
                    guard: StepGuard::at_least(
                        StatValue::Count(CountFilter::in_your_graveyard(
                            INSTANT_KIND | SORCERY_KIND,
                        )),
                        2,
                    ),
                    skip: 1,
                },
                Instruction::UntapRememberedMovedPermanents,
            ],
        ),
        ..CardRules::EMPTY
    };
    struct ResetEntryReplacement;
    impl Drop for ResetEntryReplacement {
        fn drop(&mut self) {
            zone_replacements::TEST_REDIRECT_ENTRY_TO_EXILE.with(|slot| slot.set(None));
        }
    }
    let spell = Card::from_name("Silver Scrutiny").unwrap();
    let _rules = fixture_rules::activate(&[(spell, &REVEAL_LANDS)]);
    let player = Player::P1;
    for (spell_mastery, x, redirect) in [
        (false, 4, false),
        (true, 4, false),
        (true, 4, true),
        (true, 0, false),
    ] {
        let mut game = scenario(player);
        clear_library(&mut game, player);
        let existing = put(&mut game, player, "Island", Zone::Battlefield);
        game.state.objects[existing as usize].tapped = true;
        put(&mut game, player, "Shock", Zone::Graveyard);
        put(&mut game, player.other(), "Shock", Zone::Graveyard);
        put(&mut game, player, "Hill Giant", Zone::Graveyard);
        if spell_mastery {
            put(&mut game, player, "Divination", Zone::Graveyard);
        }

        let unlooked = put(&mut game, player, "Swamp", Zone::Library);
        let first_land = put(&mut game, player, "Forest", Zone::Library);
        let first_spell = put(&mut game, player, "Ornithopter", Zone::Library);
        let second_land = put(&mut game, player, "Mountain", Zone::Library);
        let second_spell = put(&mut game, player, "Giant Growth", Zone::Library);
        let source = spawn(&mut game, player, spell, Zone::Hand);
        act(&mut game, Action::AnnounceCast { card: source });
        act(&mut game, Action::ChooseX { value: x });
        pay(&mut game);
        let _reset = ResetEntryReplacement;
        if redirect {
            zone_replacements::TEST_REDIRECT_ENTRY_TO_EXILE
                .with(|slot| slot.set(Some(game.object_ref(second_land))));
        }
        settle(&mut game);

        assert!(game.object_view(existing).tapped);
        assert_eq!(game.object_view(source).zone, Zone::Graveyard);
        let public = game.observe(player.other());
        let library = &game.state.players[player.index()].library;
        if x == 0 {
            assert!(public.zone_reveals.is_empty());
            assert_eq!(
                library.as_slice(),
                &[unlooked, first_land, first_spell, second_land, second_spell]
            );
            continue;
        }

        assert_eq!(public.zone_reveals.len(), 4);
        assert_eq!(game.object_view(first_land).zone, Zone::Battlefield);
        assert_eq!(game.object_view(first_land).tapped, !spell_mastery);
        assert_eq!(
            game.object_view(second_land).zone,
            if redirect {
                Zone::Exile
            } else {
                Zone::Battlefield
            }
        );
        if !redirect {
            assert_eq!(game.object_view(second_land).tapped, !spell_mastery);
        }
        assert_eq!(library.last(), Some(&unlooked));
        assert_eq!(library.len(), 3);
        assert!(library.contains(&first_spell));
        assert!(library.contains(&second_spell));
    }
}

const SHUFFLE_AND_DEPLOY: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ShuffleHandsAndOwnedPermanentsThenDraw,
            Instruction::DeployHandLandsEach,
            Instruction::ExileResolvingSpell,
        ],
    ),
    ..CardRules::EMPTY
};

#[test]
fn the_wheel_counts_actual_owned_permanents_and_finishes_draws_in_turn_order() {
    const FIRST_DRAW: CardRules = CardRules {
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::RevealFirstDraw { trigger: 0 }],
        }],
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::RevealedFirstDraw,
            targets: TargetPlan::NONE,
            program: &[Instruction::gain_life(1)],
        }],
        effect: Effect::Creature(3, 3),
        ..CardRules::EMPTY
    };
    struct ResetMovePrevention;
    impl Drop for ResetMovePrevention {
        fn drop(&mut self) {
            zone_replacements::TEST_PREVENT_ZONE_MOVE.with(|slot| slot.set(None));
        }
    }
    let spell = Card::from_name("Opt").unwrap();
    let _rules =
        fixture_rules::activate(&[(spell, &SHUFFLE_AND_DEPLOY), (Card::HillGiant, &FIRST_DRAW)]);
    let active = Player::P0;
    let other = active.other();
    let mut game = scenario(active);
    clear_library(&mut game, active);
    clear_library(&mut game, other);
    let stolen = put(&mut game, active, "Forest", Zone::Battlefield);
    let protected = put(&mut game, active, "Hill Giant", Zone::Battlefield);
    let phased = put(&mut game, active, "Bear Cub", Zone::Battlefield);
    let mountain = put(&mut game, active, "Mountain", Zone::Hand);
    let below = put(&mut game, active, "Forest", Zone::Library);
    let token = spawn(&mut game, active, Card::DrakeToken, Zone::Battlefield);
    let grave = put(&mut game, active, "Grizzly Bears", Zone::Graveyard);
    let island = put(&mut game, other, "Island", Zone::Battlefield);
    let shock = put(&mut game, other, "Shock", Zone::Hand);
    let source = spawn(&mut game, other, spell, Zone::Hand);

    game.change_controller(game.object_ref(stolen), other);
    assert_eq!(game.object_view(stolen).controller, other);
    game.phase_out_batch(&[phased]);
    let _reset = ResetMovePrevention;
    zone_replacements::TEST_PREVENT_ZONE_MOVE
        .with(|slot| slot.set(Some(game.object_ref(protected))));
    act(&mut game, Action::Pass);
    cast(&mut game, source, None);
    passes(&mut game);

    assert_eq!(game.actor(), Some(active));
    assert!(game.observe(active).first_draw_reveal.is_some());
    assert!(game.observe(other).first_draw_reveal.is_none());
    assert_eq!(game.state.players[active.index()].cards_drawn_this_turn, 1);
    assert_eq!(game.state.players[other.index()].cards_drawn_this_turn, 0);
    act(&mut game, Action::DeclineDrawnCardReveal);

    assert_eq!(game.actor(), Some(active));
    assert_eq!(game.state.players[active.index()].cards_drawn_this_turn, 3);
    assert_eq!(game.state.players[other.index()].cards_drawn_this_turn, 2);
    assert_eq!(game.object_view(protected).zone, Zone::Battlefield);
    assert_eq!(game.object_view(phased).zone, Zone::PhasedOut);
    assert_eq!(game.object_view(grave).zone, Zone::Graveyard);
    assert_ne!(game.object_view(token).zone, Zone::Hand);
    assert!(
        [stolen, mountain, below, island, shock]
            .into_iter()
            .all(|id| game.object_view(id).zone == Zone::Hand)
    );
    assert_eq!(game.object_view(stolen).owner, active);
    assert_eq!(game.object_view(stolen).controller, active);

    let stolen_ref = game.object_ref(stolen);
    act(
        &mut game,
        Action::ChooseHandCard {
            object: Some(stolen_ref),
        },
    );
    act(&mut game, Action::ChooseHandCard { object: None });
    assert_eq!(game.actor(), Some(other));
    assert_eq!(game.object_view(stolen).zone, Zone::Hand);
    let island_ref = game.object_ref(island);
    act(
        &mut game,
        Action::ChooseHandCard {
            object: Some(island_ref),
        },
    );
    act(&mut game, Action::ChooseHandCard { object: None });
    settle(&mut game);

    assert_eq!(game.object_view(stolen).zone, Zone::Battlefield);
    assert_eq!(game.object_view(island).zone, Zone::Battlefield);
    assert_eq!(game.object_view(source).zone, Zone::Exile);
    assert!(game.outcome().is_none());
}

#[test]
fn two_token_only_empty_library_draws_lose_at_the_same_state_based_boundary() {
    let spell = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(spell, &SHUFFLE_AND_DEPLOY)]);
    let active = Player::P0;
    let mut game = scenario(active);
    for player in [active, active.other()] {
        clear_library(&mut game, player);
        spawn(&mut game, player, Card::DrakeToken, Zone::Battlefield);
    }
    let source = spawn(&mut game, active, spell, Zone::Hand);
    cast(&mut game, source, None);
    passes(&mut game);

    // The spell is still resolving after both attempted draws. Each player
    // finishes the empty land selection before state-based losses are checked.
    assert!(game.outcome().is_none());
    for player in [active, active.other()] {
        assert_eq!(game.actor(), Some(player));
        assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 0);
        assert!(game.state.players[player.index()].attempted_empty_draw);
        act(&mut game, Action::ChooseHandCard { object: None });
    }
    assert_eq!(game.outcome(), Some(Outcome::Draw));
    assert_eq!(game.object_view(source).zone, Zone::Exile);
}
