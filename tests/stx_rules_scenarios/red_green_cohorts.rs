//! The recipient of a copy and the controller at entry are both object-specific.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};

const OTHERS: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::creature_you_control()),
        &[Instruction::CopyTargetToOtherControlledCreaturesNonlegendary],
    ),
    ..CardRules::EMPTY
};

const ENTERED: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::PutGroupCountersOnControllerEntrants {
            filters: &[BattlefieldFilter {
                kinds: 1,
                relation: -1,
                nonland: false,
                tapped: None,
                without: Keywords::NONE,
                subtype: None,
                max_mana: u32::MAX,
            }],
            kind: CounterKind::PlusOne,
            amount: 1,
        }],
    ),
    ..CardRules::EMPTY
};

const STEAL: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[Instruction::GainControlUntilEndTurn],
    ),
    ..CardRules::EMPTY
};

#[test]
fn temporary_copies_keep_token_status_and_copy_the_nonlegendary_exception() {
    let opt = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(opt, &OTHERS)]);
    let p = Player::P1;
    let mut game = scenario(p);
    let donor = put(&mut game, p, "Krenko, Mob Boss", Zone::Battlefield);
    let recipient = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    let token = game.create_token_batch_capture(p, Card::DrakeToken, 1, false, None, true)[0].card;
    let opponent = put(&mut game, p.other(), "Hill Giant", Zone::Battlefield);
    game.add_counter(donor, CounterKind::PlusOne, 4);
    game.add_counter(recipient, CounterKind::PlusOne, 1);
    let spell = spawn(&mut game, p, opt, Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: spell });
    let target = Action::ChooseTarget {
        target: Target::Card(donor),
    };
    let checkpoint = game.snapshot();
    let mut indexed = game.clone();
    let index = indexed
        .legal_actions()
        .iter()
        .position(|a| *a == target)
        .unwrap();
    indexed.apply_index(p, indexed.revision(), index).unwrap();
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(opponent),
        },
    );
    act(&mut game, target.clone());
    assert_eq!(game.snapshot(), indexed.snapshot());
    for branch in [&mut game, &mut indexed] {
        pay(branch);
        settle(branch);
        assert!(branch.object_view(donor).is_legendary());
        for id in [recipient, token] {
            let view = branch.object_view(id);
            assert_eq!(view.name, "Krenko, Mob Boss");
            assert!(!view.is_legendary());
            assert_eq!(
                branch
                    .copiable_recipe(branch.object_ref(id))
                    .overrides
                    .unwrap()
                    .legendary,
                Some(false)
            );
        }
        assert!(!branch.object_view(recipient).is_token());
        assert!(branch.object_view(token).is_token());
        assert_eq!(stats(branch, recipient), (4, 4));
        assert_eq!(stats(branch, token), (3, 3));
        assert_eq!(branch.object_view(opponent).name, "Hill Giant");
    }
    assert_eq!(game.snapshot(), indexed.snapshot());
    let late = put(&mut game, p, "Goblin Piker", Zone::Hand);
    cast(&mut game, late, None);
    settle(&mut game);
    assert_eq!(game.object_view(late).name, "Goblin Piker");
    game.state.step = Step::Main2;
    let turn = game.state.turn;
    for _ in 0..12 {
        if game.state.turn != turn {
            break;
        }
        act(&mut game, Action::Pass);
    }
    assert_ne!(game.state.turn, turn);
    assert_eq!(game.object_view(recipient).name, "Grizzly Bears");
    assert!(game.object_view(token).has_subtype("Drake"));
    indexed.restore(&checkpoint).unwrap();
    assert!(indexed.legal_actions().contains(&target));
    assert_eq!(indexed.object_view(recipient).name, "Grizzly Bears");
}

#[test]
fn entrant_counters_follow_the_controller_at_entry_through_both_control_changes() {
    let opt = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(opt, &STEAL), (Card::Divination, &ENTERED)]);
    for p in [Player::P0, Player::P1] {
        let mut game = scenario(p.other());
        let old = put(&mut game, p, "Hill Giant", Zone::Battlefield);
        game.state.step = Step::Main2;
        for _ in 0..32 {
            if game.state.active == p && game.state.step == Step::Main1 {
                break;
            }
            act(&mut game, Action::Pass);
        }
        assert_eq!((game.state.active, game.state.step), (p, Step::Main1));
        assert_eq!(game.object_view(old).entry_controller_this_turn, None);
        for player in &mut game.state.players {
            player.mana = [8; 6];
        }
        let ours = put(&mut game, p, "Grizzly Bears", Zone::Hand);
        let theirs = put(&mut game, p.other(), "Goblin Piker", Zone::Hand);
        game.move_object(ours, Zone::Battlefield);
        game.move_object(theirs, Zone::Battlefield);
        let steal = spawn(&mut game, p, opt, Zone::Hand);
        cast(&mut game, steal, Some(Target::Card(theirs)));
        settle(&mut game);
        let steal = spawn(&mut game, p.other(), opt, Zone::Hand);
        act(&mut game, Action::Pass);
        cast(&mut game, steal, Some(Target::Card(ours)));
        settle(&mut game);
        assert_eq!(game.object_view(ours).controller, p.other());
        assert_eq!(game.object_view(theirs).controller, p);
        let spell = spawn(&mut game, p, Card::Divination, Zone::Hand);
        cast(&mut game, spell, None);
        settle(&mut game);
        assert_eq!(game.counter_count(ours, CounterKind::PlusOne), 1);
        assert_eq!(game.counter_count(theirs, CounterKind::PlusOne), 0);
        assert_eq!(game.counter_count(old, CounterKind::PlusOne), 0);
    }
}
