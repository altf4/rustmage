//! Shared multiple-kicker rules, exercised through ordinary paid casts.

use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::cards::*;
use rustmage_core::engine::*;

const FIRST: ManaCost = ManaCost {
    colored: [0, 1, 0, 0, 0, 0],
    generic: 0,
};
const SECOND: ManaCost = ManaCost {
    colored: [0, 0, 1, 0, 0, 0],
    generic: 0,
};
const ENTRY: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfKicked,
            targets: TargetPlan::NONE,
            program: &[Instruction::GainLifeScaled(
                PlayerSet::Controller,
                AmountValue::KickerCount,
            )],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfKickedAtLeast(2),
            targets: TargetPlan::NONE,
            program: &[Instruction::GainLife(PlayerSet::Controller, 3)],
        },
    ],
    extras: &CardExtras {
        independent_kicker_costs: Some([FIRST, SECOND]),
        kicked_entry_counters: 2,
        entry_mill_per_kick: 3,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

fn settle_kicker(game: &mut Game) {
    while matches!(game.state.pending, Pending::OrderTriggers { .. }) {
        choose(game, |action| matches!(action, Action::PutTrigger { .. }));
    }
    settle(game);
}

#[test]
fn independently_funded_kicker_slots_retain_entry_count_through_owned_branches() {
    let player = Player::P0;
    let bear = Card::from_name("Bear Cub").unwrap();
    let _rules = fixture_rules::activate(&[(bear, &ENTRY)]);
    let mut root = scenario(player);
    root.state.players[player.index()].mana = [0, 1, 1, 0, 1, 1];
    let card = spawn(&mut root, player, bear, Zone::Hand);
    let mut one_color = root.clone();
    one_color.state.players[player.index()].mana[2] = 0;
    act(&mut one_color, Action::AnnounceCast { card });
    reject(&mut one_color, Action::ChooseKickerCosts { slots: 2 });
    reject(&mut one_color, Action::ChooseKickerCosts { slots: 3 });
    assert!(
        one_color
            .legal_actions()
            .contains(&Action::ChooseKickerCosts { slots: 1 })
    );

    act(&mut root, Action::AnnounceCast { card });
    reject(&mut root, Action::ChooseKicker { pay: true });
    reject(&mut root, Action::ChooseKickerCosts { slots: 4 });
    let original = root.snapshot();
    let mut restored = root.clone();
    let actions = root.legal_actions();
    let mut indexed = root.clone();
    let mut branches = (0..=3)
        .map(|slots| (slots, root.clone()))
        .collect::<Vec<_>>();
    drop(root);

    for (slots, game) in &mut branches {
        let choice = Action::ChooseKickerCosts { slots: *slots };
        act(game, choice.clone());
        let index = actions.iter().position(|action| *action == choice).unwrap();
        indexed.restore(&original).unwrap();
        indexed
            .apply_index(player, indexed.revision(), index)
            .unwrap();
        assert_eq!(indexed.snapshot(), game.snapshot());
        restored.restore(&original).unwrap();
        act(&mut restored, choice);
        assert_eq!(restored.snapshot(), game.snapshot());

        pay(game);
        let receipt = game.state.stack.last().unwrap().cast.unwrap();
        assert_eq!(receipt.kicker_slots, Some(*slots));
        assert_eq!(receipt.kicker, Some(*slots != 0));
        assert_eq!(
            receipt.payment,
            [
                0,
                u32::from(*slots & 1 != 0),
                u32::from(*slots & 2 != 0),
                0,
                1,
                1
            ]
        );

        act(game, Action::Pass);
        act(game, Action::Pass);
        let count = u64::from(slots.count_ones());
        assert!(game.on_battlefield(card));
        assert_eq!(
            game.state.objects[card as usize].counters.plus_one,
            2 * count
        );
        assert_eq!(
            game.state.players[player.index()].library.len(),
            8 - 3 * count as usize
        );
        assert_eq!(game.state.players[player.index()].life, 20);
        settle_kicker(game);
        let bonus = if *slots == 3 { 3 } else { 0 };
        assert_eq!(
            game.state.players[player.index()].life,
            20 + i128::from(count) + bonus
        );
    }
}

#[test]
fn copying_a_kicked_permanent_spell_copies_the_choice_without_another_cast() {
    let player = Player::P0;
    let bear = Card::from_name("Bear Cub").unwrap();
    let _rules = fixture_rules::activate(&[(bear, &ENTRY)]);
    let mut game = scenario(player);
    let card = spawn(&mut game, player, bear, Zone::Hand);
    let copier = put(&mut game, player, "See Double", Zone::Hand);
    put(&mut game, player, "Rest in Peace", Zone::Battlefield);
    let milled = game.state.players[player.index()]
        .library
        .iter()
        .rev()
        .take(6)
        .copied()
        .collect::<Vec<_>>();
    act(&mut game, Action::AnnounceCast { card });
    act(&mut game, Action::ChooseKickerCosts { slots: 2 });
    pay(&mut game);

    act(&mut game, Action::AnnounceCast { card: copier });
    act(&mut game, Action::ChooseMode { mode: 0 });
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Spell(card),
        },
    );
    pay(&mut game);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    let copy = game.state.stack.last().unwrap();
    assert!(copy.is_copy);
    assert_eq!(copy.cast.unwrap().kicker_slots, Some(2));
    assert_eq!(copy.cast.unwrap().payment, [0; 6]);
    let token = copy.source.unwrap().id;
    settle(&mut game);
    assert!(game.object_view(token).is_token());
    assert_eq!(game.state.objects[token as usize].counters.plus_one, 2);
    assert_eq!(game.state.objects[card as usize].counters.plus_one, 2);
    assert_eq!(game.state.players[player.index()].life, 22);
    for id in milled {
        assert_eq!(game.object_view(id).zone, Zone::Exile);
    }
}

#[test]
fn a_card_put_onto_the_battlefield_from_a_graveyard_has_no_kicker_receipt() {
    let player = Player::P0;
    let bear = Card::from_name("Bear Cub").unwrap();
    let _rules = fixture_rules::activate(&[(bear, &ENTRY)]);
    let mut game = scenario(player);
    let card = spawn(&mut game, player, bear, Zone::Graveyard);
    let reanimation = put(&mut game, player, "Zombify", Zone::Hand);
    cast(&mut game, reanimation, Some(Target::Card(card)));
    settle(&mut game);
    assert!(game.on_battlefield(card));
    assert_eq!(game.state.objects[card as usize].counters.plus_one, 0);
    assert_eq!(game.state.players[player.index()].library.len(), 8);
    assert_eq!(game.state.players[player.index()].life, 20);
}

#[test]
fn a_mill_replacement_choice_resumes_the_same_entry_only_once() {
    let player = Player::P0;
    let bear = Card::from_name("Bear Cub").unwrap();
    let _rules = fixture_rules::activate(&[(bear, &ENTRY)]);
    let mut game = scenario(player);
    let card = spawn(&mut game, player, bear, Zone::Hand);
    let replaced = put(&mut game, player, "Progenitus", Zone::Library);
    put(
        &mut game,
        player.other(),
        "Rest in Peace",
        Zone::Battlefield,
    );
    act(&mut game, Action::AnnounceCast { card });
    act(&mut game, Action::ChooseKickerCosts { slots: 1 });
    pay(&mut game);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert!(matches!(
        game.state.pending,
        Pending::ZoneReplacement { .. }
    ));
    assert_eq!(game.object_view(card).zone, Zone::Stack);
    assert_eq!(game.state.players[player.index()].library.len(), 9);
    let checkpoint = game.snapshot();

    for (effect, destination, remaining) in [
        (ZoneReplacementKind::Exile, Zone::Exile, 6),
        (ZoneReplacementKind::RevealShuffle, Zone::Library, 7),
    ] {
        let action = Action::ChooseZoneReplacement { effect };
        let index = game
            .legal_actions()
            .iter()
            .position(|a| *a == action)
            .unwrap();
        let mut raw = game.clone();
        act(&mut raw, action);
        let mut indexed = game.clone();
        indexed
            .apply_index(player, indexed.revision(), index)
            .unwrap();
        assert_eq!(raw.snapshot(), indexed.snapshot());
        assert_eq!(raw.object_view(replaced).zone, destination);
        assert!(raw.on_battlefield(card));
        assert_eq!(raw.state.players[player.index()].library.len(), remaining);
        settle(&mut raw);
        assert_eq!(raw.state.players[player.index()].life, 21);
        indexed.restore(&checkpoint).unwrap();
        assert_eq!(game.snapshot(), indexed.snapshot());
    }
}

#[test]
fn kicked_entry_keywords_belong_to_the_incarnation_not_the_counters() {
    const RULES: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        extras: &CardExtras {
            kicker_cost: Some(FIRST),
            kicked_entry_counters: 2,
            kicked_entry_keywords: Keywords::FLYING,
            ..CardExtras::EMPTY
        },
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &RULES)]);
    let player = Player::P0;
    for kicked in [false, true] {
        let mut g = scenario(player);
        let card = put(&mut g, player, "Grizzly Bears", Zone::Hand);
        act(&mut g, Action::AnnounceCast { card });
        act(&mut g, Action::ChooseKicker { pay: kicked });
        pay(&mut g);
        settle(&mut g);
        assert_eq!(g.keywords(card).contains(Keywords::FLYING), kicked);
        assert_eq!(
            g.counter_count(card, CounterKind::PlusOne),
            if kicked { 2 } else { 0 }
        );
        g.remove_all_counters(card);
        assert_eq!(g.counter_count(card, CounterKind::PlusOne), 0);
        assert_eq!(g.keywords(card).contains(Keywords::FLYING), kicked);
        g.move_object(card, Zone::Exile);
        g.move_object(card, Zone::Battlefield);
        assert!(!g.keywords(card).contains(Keywords::FLYING));
    }
}
