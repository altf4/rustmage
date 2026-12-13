//! Zone-aware creature searches and post-mill recovery.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const SEARCH_ON_DEATH: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDies,
        targets: TargetPlan::NONE,
        program: &[Instruction::Search(SearchSpec {
            filter: SearchFilter::CreaturePowerOrToughnessAtLeast(6),
            maximum: 1,
            destination: SearchDestination::Hand,
            tapped: false,
            reveal: true,
        })],
    }],
    ..CardRules::EMPTY
};

fn apply_both(game: &mut Game, action: Action) {
    let saved = game.snapshot();
    let mut indexed = game.clone();
    let actor = indexed.actor().unwrap();
    let index = indexed
        .legal_actions()
        .iter()
        .position(|a| *a == action)
        .unwrap();
    indexed
        .apply_index(actor, indexed.revision(), index)
        .unwrap();
    act(game, action.clone());
    assert_eq!(indexed.snapshot(), game.snapshot());
    indexed.restore(&saved).unwrap();
    act(&mut indexed, action);
    assert_eq!(indexed.snapshot(), game.snapshot());
}

#[test]
fn death_search_accepts_either_stat_and_all_zone_cdas_and_reveals_only_the_found_card() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &SEARCH_ON_DEATH)]);
    for (player, previous_creatures) in [(Player::P0, 4), (Player::P1, 5)] {
        let opponent = player.other();
        let mut game = scenario(player);
        let source = put(&mut game, player, "Hill Giant", Zone::Battlefield);
        let power = put(&mut game, player, "Shakedown Heavy", Zone::Library);
        let toughness = put(&mut game, player, "Rune-Sealed Wall", Zone::Library);
        let dynamic = put(&mut game, player, "Old Stickfingers", Zone::Library);
        let small = put(&mut game, player, "Shivan Dragon", Zone::Library);
        let vehicle = put(&mut game, player, "Thundersteel Colossus", Zone::Library);
        let wrong_owner = put(&mut game, opponent, "Shakedown Heavy", Zone::Library);
        for _ in 0..previous_creatures {
            put(&mut game, player, "Bear Cub", Zone::Graveyard);
        }
        let removal = put(&mut game, player, "Murder", Zone::Hand);
        cast(&mut game, removal, Some(Target::Card(source)));
        for _ in 0..8 {
            if matches!(game.state.pending, Pending::EffectSearch { .. }) {
                break;
            }
            choose(&mut game, |action| {
                matches!(action, Action::Pass | Action::PutTrigger { .. })
            });
        }
        assert_eq!(game.object_view(source).zone, Zone::Graveyard);
        assert_eq!(game.actor(), Some(player));
        assert!(game.observe(player).search_choice.unwrap().reveal);
        assert!(game.observe(opponent).search_choice.is_none());
        let actions = game.legal_actions();
        for card in [power, toughness] {
            assert!(actions.contains(&Action::ChooseSearch { card }));
        }
        for card in [small, vehicle, wrong_owner] {
            reject(&mut game, Action::ChooseSearch { card });
        }
        let qualifies = previous_creatures + 1 >= 6;
        assert_eq!(
            actions.contains(&Action::ChooseSearch { card: dynamic }),
            qualifies
        );
        if !qualifies {
            reject(&mut game, Action::ChooseSearch { card: dynamic });
        }
        let rng = game.state.rng;
        let mut failed_to_find = game.clone();
        act(&mut failed_to_find, Action::FinishSearch);
        assert!(failed_to_find.observe(opponent).zone_reveals.is_empty());
        assert_ne!(failed_to_find.state.rng, rng);

        let found = if qualifies { dynamic } else { toughness };
        apply_both(&mut game, Action::ChooseSearch { card: found });
        assert!(game.observe(opponent).zone_reveals.is_empty());
        apply_both(&mut game, Action::FinishSearch);
        assert_eq!(game.object_view(found).zone, Zone::Hand);
        assert_eq!(
            game.observe(opponent).zone_reveals,
            [ZoneRevealView {
                card: game.object_view(found).card,
                owner: player,
                from: Zone::Library,
            }]
        );
        assert_ne!(game.state.rng, rng);
    }
}

const MILL_AND_RECOVER: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::Mill(PlayerSet::Controller, MillAmount::Fixed(3)),
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::ReturnGraveyardToHandAsCost(SearchFilter::AnyOf(&[
                    SearchFilter::Subtype("Elf"),
                    SearchFilter::Land,
                ])),
                players: PlayerSet::Controller,
                filter: SacrificeFilter {
                    kinds: 0,
                    subtype: None,
                    keywords: Keywords::NONE,
                    source_only: false,
                    other: false,
                    nonland: false,
                    tokens: None,
                    artifact_enchantment_or_token: false,
                },
                amount: 1,
                optional_skip: None,
            },
            Instruction::IfAmountAtLeast {
                value: AmountValue::MovedCountShortfall(1),
                minimum: 1,
                skip: 1,
            },
            Instruction::Draw(PlayerSet::Controller, 1),
        ],
    ),
    ..CardRules::EMPTY
};

fn start_recovery(game: &mut Game, player: Player) {
    let spell = put(game, player, "Divination", Zone::Hand);
    cast(game, spell, None);
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn recovery_must_choose_one_old_or_new_owned_elf_or_land_including_a_kindred_instant() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &MILL_AND_RECOVER)]);
    let player = Player::P1;
    let mut game = scenario(player);
    let old = put(&mut game, player, "Island", Zone::Graveyard);
    let enemy = put(&mut game, player.other(), "Forest", Zone::Graveyard);
    let fourth = put(&mut game, player, "Shivan Dragon", Zone::Library);
    let creature = put(&mut game, player, "Llanowar Elves", Zone::Library);
    let kindred = put(&mut game, player, "Nameless Inversion", Zone::Library);
    let wrong = put(&mut game, player, "Murder", Zone::Library);
    start_recovery(&mut game, player);
    assert!(matches!(game.state.pending, Pending::EffectChoice { .. }));
    assert_eq!(
        game.state.players[player.index()].library.last(),
        Some(&fourth)
    );
    for card in [creature, kindred, wrong] {
        assert_eq!(game.object_view(card).zone, Zone::Graveyard);
    }
    for card in [wrong, enemy] {
        let object = game.object_ref(card);
        reject(&mut game, Action::SelectGraveyardReturn { object });
    }
    for action in [
        Action::DeclineEffectPayment,
        Action::ChooseOptional { accept: false },
        Action::FinishGraveyardReturn,
        Action::FinishEffectChoice,
    ] {
        reject(&mut game, action);
    }
    for card in [old, creature, kindred] {
        let mut branch = game.clone();
        apply_both(
            &mut branch,
            Action::SelectGraveyardReturn {
                object: game.object_ref(card),
            },
        );
        for candidate in [old, creature, kindred] {
            assert_eq!(
                branch.object_view(candidate).zone,
                if candidate == card {
                    Zone::Hand
                } else {
                    Zone::Graveyard
                }
            );
        }
        assert_eq!(
            branch.state.players[player.index()].cards_drawn_this_turn,
            0
        );
        assert_eq!(branch.object_view(fourth).zone, Zone::Library);
    }
}

#[test]
fn an_empty_eligible_graveyard_draws_the_fourth_card_even_if_milled_lands_went_to_exile() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &MILL_AND_RECOVER)]);
    for (player, replaces_mill) in [(Player::P0, false), (Player::P1, true)] {
        let mut game = scenario(player);
        let fourth = put(&mut game, player, "Shivan Dragon", Zone::Library);
        put(&mut game, player.other(), "Forest", Zone::Graveyard);
        let names = if replaces_mill {
            put(
                &mut game,
                player.other(),
                "Leyline of the Void",
                Zone::Battlefield,
            );
            ["Island", "Nameless Inversion", "Llanowar Elves"]
        } else {
            ["Murder", "Bear Cub", "Shock"]
        };
        let top = names.map(|name| put(&mut game, player, name, Zone::Library));
        start_recovery(&mut game, player);
        settle(&mut game);
        for card in top {
            assert_eq!(
                game.object_view(card).zone,
                if replaces_mill {
                    Zone::Exile
                } else {
                    Zone::Graveyard
                }
            );
        }
        assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
        assert_eq!(game.object_view(fourth).zone, Zone::Hand);
        assert!(
            !game
                .observe(player.other())
                .objects
                .iter()
                .any(|object| object.id == fourth)
        );
    }
}

#[test]
fn a_replaced_return_pays_the_cost_but_a_prohibited_return_cannot_be_chosen() {
    struct ClearZoneRules;
    impl Drop for ClearZoneRules {
        fn drop(&mut self) {
            zone_replacements::TEST_EXILE_INSTEAD_OF_HAND.with(|slot| slot.set(None));
            zone_replacements::TEST_PREVENT_ZONE_MOVE.with(|slot| slot.set(None));
        }
    }

    let _rules = fixture_rules::activate(&[(Card::Divination, &MILL_AND_RECOVER)]);
    let player = Player::P0;
    for blocked in [false, true] {
        let _reset = ClearZoneRules;
        let mut game = scenario(player);
        let land = put(&mut game, player, "Island", Zone::Graveyard);
        let object = game.object_ref(land);
        let fourth = put(&mut game, player, "Shivan Dragon", Zone::Library);
        for _ in 0..3 {
            put(&mut game, player, "Bear Cub", Zone::Library);
        }
        if blocked {
            zone_replacements::TEST_PREVENT_ZONE_MOVE.with(|slot| slot.set(Some(object)));
        } else {
            zone_replacements::TEST_EXILE_INSTEAD_OF_HAND.with(|slot| slot.set(Some(object)));
        }
        start_recovery(&mut game, player);
        if blocked {
            assert_eq!(game.object_view(land).reference, object);
            assert_eq!(game.object_view(land).zone, Zone::Graveyard);
            assert_eq!(game.object_view(fourth).zone, Zone::Hand);
            assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
        } else {
            apply_both(&mut game, Action::SelectGraveyardReturn { object });
            assert_eq!(game.object_view(land).zone, Zone::Exile);
            assert_eq!(game.object_view(fourth).zone, Zone::Library);
            assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 0);
        }
    }
}
