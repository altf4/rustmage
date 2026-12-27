//! Guilds of Ravnica mechanics exercised with typed rules fixtures.
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::authored::CardRules, cards::*, engine::*};

const DRAW_LOOK: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::ReplaceDrawWithTopThreeChooseHandRestGraveyard],
    }],
    ..CardRules::EMPTY
};

const DRAW_WITH_FOLLOWUP: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::DrawThenDiscardIfDrew {
            amount: AmountValue::ControllerHandDeficit(2),
            discard: 1,
        }],
    ),
    ..CardRules::EMPTY
};

#[test]
fn mandatory_draw_look_keeps_each_cohort_private_and_skips_actual_draw_followups() {
    let giant = Card::from_name("Hill Giant").unwrap();
    let opt = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(giant, &DRAW_LOOK), (opt, &DRAW_WITH_FOLLOWUP)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        spawn(&mut game, player, giant, Zone::Battlefield);
        let spell = spawn(&mut game, player, opt, Zone::Hand);
        let cards = ["Plains", "Island", "Shock", "Mountain", "Swamp", "Bear Cub"]
            .map(|name| put(&mut game, player, name, Zone::Library));
        cast(&mut game, spell, None);
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);

        let pick = Action::SelectLibrary { card: cards[4] };
        let first = game.observe(player).library_selection.unwrap();
        assert_eq!(
            first.candidates,
            [cards[5], cards[4], cards[3]].map(|card| game.object_ref(card))
        );
        assert!(game.observe(player.other()).library_selection.is_none());
        assert_eq!((first.minimum, first.maximum), (1, 1));
        assert_eq!(first.remainder, "graveyard");
        assert!(
            !game
                .legal_actions()
                .contains(&Action::FinishLibrarySelection)
        );
        let start = game.snapshot();
        assert!(game.apply(player.other(), pick.clone()).is_err());
        assert!(
            game.apply(player, Action::SelectLibrary { card: cards[2] })
                .is_err()
        );
        assert_eq!(game.snapshot(), start);
        let index = game
            .legal_actions()
            .iter()
            .position(|action| action == &pick)
            .unwrap();
        act(&mut game, pick.clone());
        let second = game.snapshot();
        game.restore(&start).unwrap();
        game.apply_index(player, game.revision(), index).unwrap();
        assert_eq!(game.snapshot(), second);

        let choice = game.observe(player).library_selection.unwrap();
        assert_eq!(
            choice.candidates,
            [cards[2], cards[1], cards[0]].map(|card| game.object_ref(card))
        );
        assert!(game.apply(player, pick).is_err());
        act(&mut game, Action::SelectLibrary { card: cards[0] });
        settle(&mut game);
        for (index, card) in cards.into_iter().enumerate() {
            let expected = if [0, 4].contains(&index) {
                Zone::Hand
            } else {
                Zone::Graveyard
            };
            assert_eq!(game.object_view(card).zone, expected);
        }
        assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 0);
    }
}

#[test]
fn draw_step_replacement_works_without_a_spell_and_when_the_library_is_empty() {
    let giant = Card::from_name("Hill Giant").unwrap();
    let _rules = fixture_rules::activate(&[(giant, &DRAW_LOOK)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let previous = game.state.players[player.index()].library.clone();
    for card in previous {
        game.move_object(card, Zone::Exile);
    }
    spawn(&mut game, player, giant, Zone::Battlefield);
    let one = put(&mut game, player, "Plains", Zone::Library);
    let two = put(&mut game, player, "Island", Zone::Library);
    let three = put(&mut game, player, "Swamp", Zone::Library);
    game.state.step = Step::Upkeep;
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert_eq!(game.state.step, Step::Draw);
    assert!(game.state.resolving.is_none());
    act(&mut game, Action::SelectLibrary { card: one });
    assert_eq!(game.object_view(one).zone, Zone::Hand);
    assert_eq!(game.object_view(two).zone, Zone::Graveyard);
    assert_eq!(game.object_view(three).zone, Zone::Graveyard);
    assert_eq!(game.state.pending, Pending::Priority);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 0);

    game.state.step = Step::Upkeep;
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert_eq!(game.state.step, Step::Draw);
    assert_eq!(game.state.pending, Pending::Priority);
    assert!(game.outcome().is_none());
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 0);
}

const POWER_COLLECTOR: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::OtherControlledCreatureEntersOrDiesIfGreaterPower,
        targets: TargetPlan::NONE,
        program: &[Instruction::PutCounters {
            subject: Subject::Source,
            kind: CounterKind::PlusOne,
            amount: 1,
        }],
    }],
    ..CardRules::EMPTY
};

#[test]
fn greater_power_collector_rechecks_the_two_events_against_its_current_power() {
    let collector_def = Card::from_name("Bear Cub").unwrap();
    let _rules = fixture_rules::activate(&[(collector_def, &POWER_COLLECTOR)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let collector = spawn(&mut game, player, collector_def, Zone::Battlefield);
        let defender = put(&mut game, player, "Portcullis Vine", Zone::Hand);
        cast(&mut game, defender, None);
        settle(&mut game);
        assert_eq!(game.counter_count(collector, CounterKind::PlusOne), 0);

        let opponent = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
        game.move_object(opponent, Zone::Graveyard);
        game.prepare_triggers();
        assert!(game.state.stack.is_empty());

        let entering = put(&mut game, player, "Grizzly Bears", Zone::Hand);
        let dying = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        cast(&mut game, entering, None);
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        assert_eq!(game.state.stack.len(), 1);
        game.move_object(dying, Zone::Graveyard);
        game.prepare_triggers();
        assert_eq!(game.state.stack.len(), 2);
        settle(&mut game);
        assert_eq!(game.counter_count(collector, CounterKind::PlusOne), 1);
    }
}

#[test]
fn greater_power_collector_uses_the_entrants_latest_departure_and_signed_power() {
    let collector_def = Card::from_name("Bear Cub").unwrap();
    let _rules = fixture_rules::activate(&[(collector_def, &POWER_COLLECTOR)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let collector = spawn(&mut game, player, collector_def, Zone::Battlefield);
    game.state.objects[collector as usize].growth.power = -3;
    let entrant = put(&mut game, player, "Grizzly Bears", Zone::Hand);
    cast(&mut game, entrant, None);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert_eq!(game.state.stack.len(), 1);

    let at_trigger = game.snapshot();
    game.state.objects[entrant as usize].growth.power = -5;
    game.move_object(entrant, Zone::Exile);
    game.move_object(entrant, Zone::Graveyard);
    settle(&mut game);
    assert_eq!(game.counter_count(collector, CounterKind::PlusOne), 0);

    game.restore(&at_trigger).unwrap();
    game.state.objects[entrant as usize].growth.power = -3;
    game.move_object(entrant, Zone::Exile);
    settle(&mut game);
    assert_eq!(game.counter_count(collector, CounterKind::PlusOne), 1);
}
