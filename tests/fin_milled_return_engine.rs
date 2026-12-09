//! A post-mill choice records the actual public card returned to hand.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const GREETER: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::Mill(PlayerSet::Controller, MillAmount::Fixed(4)),
            Instruction::SelectMilled(MilledSelectionSpec {
                filter: MilledFilter::Kinds(2),
                count: MilledCount::Range {
                    minimum: 0,
                    maximum: 1,
                },
                destination: MilledDestination::HandAndCountSubtype("Town"),
            }),
            Instruction::IfAmountAtLeast {
                value: AmountValue::MovedCount,
                minimum: 1,
                skip: 1,
            },
            Instruction::GainLife(PlayerSet::Controller, 2),
        ],
    }],
    ..CardRules::EMPTY
};

fn await_greeter(game: &mut Game, player: Player) {
    let source = spawn(game, player, Card::GrizzlyBears, Zone::Hand);
    cast(game, source, None);
    for _ in 0..4 {
        act(game, Action::Pass);
    }
    assert_eq!(game.state.pending, Pending::MilledSelection { player });
}

#[test]
fn only_an_exact_milled_town_that_enters_hand_pays_the_life_bonus() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &GREETER)]);
    let player = Player::P1;
    let opponent = player.other();
    let mut game = scenario(player);
    let deep_town = put(&mut game, player, "Vector, Imperial Capital", Zone::Library);
    let old_town = put(
        &mut game,
        player,
        "Vector, Imperial Capital",
        Zone::Graveyard,
    );
    let spell = put(&mut game, player, "Shock", Zone::Library);
    let forest = put(&mut game, player, "Forest", Zone::Library);
    let town = put(&mut game, player, "Vector, Imperial Capital", Zone::Library);
    put(&mut game, player, "Swiftfoot Boots", Zone::Library);

    await_greeter(&mut game, player);
    let exact = game.object_ref(town);
    let forest = game.object_ref(forest);
    let choice = game.observe(player).milled_choice.unwrap();
    assert_eq!(choice.candidates, [exact, forest]);
    for invalid in [spell, deep_town, old_town] {
        let object = game.object_ref(invalid);
        reject(&mut game, Action::SelectMilled { object });
    }
    let action = Action::SelectMilled { object: exact };
    let index = game
        .legal_actions()
        .iter()
        .position(|candidate| *candidate == action)
        .unwrap();
    let revision = game.revision();
    let saved = game.snapshot();
    let mut raw = game.clone();
    act(&mut raw, action.clone());
    game.apply_index(player, revision, index).unwrap();
    for branch in [&raw, &game] {
        assert_eq!(branch.object_view(town).zone, Zone::Hand);
        assert!(
            branch
                .observe(opponent)
                .known_hand
                .contains(&branch.object_ref(town))
        );
        assert_eq!(branch.state.players[player.index()].life, 22);
    }
    assert_eq!(raw.snapshot(), game.snapshot());

    raw.restore(&saved).unwrap();
    act(&mut raw, Action::SelectMilled { object: forest });
    assert_eq!(raw.object_view(forest.card).zone, Zone::Hand);
    assert_eq!(raw.object_view(town).zone, Zone::Graveyard);
    assert_eq!(raw.state.players[player.index()].life, 20);

    raw.restore(&saved).unwrap();
    act(&mut raw, Action::FinishMilledSelection);
    assert_eq!(raw.object_view(town).zone, Zone::Graveyard);
    assert_eq!(raw.state.players[player.index()].life, 20);

    raw.restore(&saved).unwrap();
    raw.move_object(town, Zone::Exile);
    reject(&mut raw, action);
    act(&mut raw, Action::FinishMilledSelection);
    assert_eq!(raw.object_view(town).zone, Zone::Exile);
    assert_eq!(raw.state.players[player.index()].life, 20);
}

#[test]
fn a_public_mill_replacement_keeps_the_actual_town_eligible() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &GREETER)]);
    let player = Player::P0;
    let mut game = scenario(player);
    put(
        &mut game,
        player.other(),
        "Rest in Peace",
        Zone::Battlefield,
    );
    let town = put(&mut game, player, "Vector, Imperial Capital", Zone::Library);
    await_greeter(&mut game, player);
    assert_eq!(game.object_view(town).zone, Zone::Exile);
    let object = game.object_ref(town);
    act(&mut game, Action::SelectMilled { object });
    assert_eq!(game.object_view(town).zone, Zone::Hand);
    assert_eq!(game.state.players[player.index()].life, 22);
}

#[test]
fn preventing_a_selected_towns_hand_move_prevents_the_life_gain() {
    struct ResetPrevention;
    impl Drop for ResetPrevention {
        fn drop(&mut self) {
            zone_replacements::TEST_PREVENT_ZONE_MOVE.with(|rule| rule.set(None));
        }
    }

    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &GREETER)]);
    let _reset = ResetPrevention;
    let player = Player::P0;
    let mut game = scenario(player);
    let town = put(&mut game, player, "Vector, Imperial Capital", Zone::Library);
    await_greeter(&mut game, player);
    let object = game.object_ref(town);
    zone_replacements::TEST_PREVENT_ZONE_MOVE.with(|rule| rule.set(Some(object)));
    act(&mut game, Action::SelectMilled { object });
    assert_eq!(game.state.pending, Pending::Priority);
    assert_eq!(game.object_ref(town), object);
    assert_eq!(game.object_view(town).zone, Zone::Graveyard);
    assert_eq!(game.state.players[player.index()].life, 20);
    assert!(!game.observe(player.other()).known_hand.contains(&object));
}

#[test]
fn optional_graveyard_top_choice_includes_an_older_battle_but_not_other_legendary_cards() {
    const RECOVERY: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::Mill(PlayerSet::Each, MillAmount::Fixed(2)),
                Instruction::CollectGraveyard,
                Instruction::SelectMilled(MilledSelectionSpec {
                    filter: MilledFilter::WideKinds(4 | 8 | 256),
                    count: MilledCount::Range {
                        minimum: 0,
                        maximum: 1,
                    },
                    destination: MilledDestination::LibraryTop,
                }),
            ],
        }],
        ..CardRules::EMPTY
    };

    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &RECOVERY)]);
    for player in [Player::P0, Player::P1] {
        let opponent = player.other();
        let mut game = scenario(player);
        let battle = put(&mut game, player, "@fixture/siege-front", Zone::Graveyard);
        let legendary = put(
            &mut game,
            player,
            "Ajani, Caller of the Pride",
            Zone::Graveyard,
        );
        let foreign = put(&mut game, opponent, "@fixture/siege-front", Zone::Graveyard);
        let bottom = put(&mut game, player, "Forest", Zone::Library);
        let milled = put(&mut game, player, "Negate", Zone::Library);
        let bad_milled = put(&mut game, player, "Bear Cub", Zone::Library);
        let foreign_milled = put(&mut game, opponent, "Opt", Zone::Library);

        await_greeter(&mut game, player);
        assert_eq!(game.object_view(milled).zone, Zone::Graveyard);
        assert_eq!(game.object_view(bad_milled).zone, Zone::Graveyard);
        assert_eq!(game.object_view(foreign_milled).zone, Zone::Graveyard);
        let original = game.object_ref(battle);
        let choice = game.observe(player).milled_choice.unwrap();
        assert_eq!(choice.candidates, [original, game.object_ref(milled)]);
        assert!(game.observe(opponent).milled_choice.is_none());
        assert!(game.observe(opponent).actions.is_empty());
        for invalid in [legendary, foreign, foreign_milled, bad_milled, bottom] {
            let object = game.object_ref(invalid);
            reject(&mut game, Action::SelectMilled { object });
        }

        let mut declined = game.clone();
        act(&mut declined, Action::FinishMilledSelection);
        assert_eq!(declined.object_ref(battle), original);
        assert_eq!(declined.object_view(battle).zone, Zone::Graveyard);
        assert_eq!(
            declined.state.players[player.index()].library.last(),
            Some(&bottom)
        );

        let action = Action::SelectMilled { object: original };
        let revision = game.revision();
        let index = game
            .legal_actions()
            .iter()
            .position(|candidate| candidate == &action)
            .unwrap();
        let saved = game.snapshot();
        let mut indexed = game.clone();
        indexed.apply_index(player, revision, index).unwrap();
        act(&mut game, action.clone());
        assert_eq!(indexed.snapshot(), game.snapshot());
        assert_ne!(game.object_ref(battle), original);
        assert_eq!(game.object_view(battle).zone, Zone::Library);
        assert_eq!(
            game.state.players[player.index()].library.last(),
            Some(&battle)
        );
        assert_eq!(game.object_view(milled).zone, Zone::Graveyard);
        indexed.restore(&saved).unwrap();
        assert_eq!(
            indexed.apply_index(player, revision, index),
            Err(Error::StaleRevision)
        );
        act(&mut indexed, action);
        assert_eq!(indexed.snapshot(), game.snapshot());
    }
}
