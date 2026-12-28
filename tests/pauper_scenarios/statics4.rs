//! Live hand limits and keyword grants on kicked permanents.
use super::permanents::play;
use crate::flows::apply_raw_and_index;
use crate::support::*;
use rustmage_core::{cards::*, engine::*};
const P: Player = Player::P0;
const Q: Player = Player::P1;

#[test]
fn maximum_hand_size_modifiers_stack_and_track_the_current_controller() {
    let mut g = scenario(P);
    let nibbler = play(&mut g, "Thought Nibbler", None);
    assert!(g.keywords(nibbler).contains(Keywords::FLYING));
    assert_eq!(g.maximum_hand_size(P), Some(5));
    let keeper = play(&mut g, "Minamo Scrollkeeper", None);
    assert!(g.keywords(keeper).contains(Keywords::DEFENDER));
    assert_eq!(g.maximum_hand_size(P), Some(6));
    let miser = play(&mut g, "Gnat Miser", None);
    assert_eq!(g.maximum_hand_size(P), Some(6));
    assert_eq!(g.maximum_hand_size(Q), Some(6));
    g.change_controller(g.object_ref(miser), Q);
    assert_eq!(g.maximum_hand_size(Q), Some(7));
    assert_eq!(g.maximum_hand_size(P), Some(5));
    g.move_object(nibbler, Zone::Graveyard);
    assert_eq!(g.maximum_hand_size(P), Some(7));
    g.move_object(miser, Zone::Graveyard);
    assert_eq!(g.maximum_hand_size(P), Some(8));
}

#[test]
fn kicked_creatures_enter_with_both_counters_and_an_independent_keyword() {
    for (name, base, bonus, kicker_cost) in [
        ("Benalish Lancer", Keywords::NONE, Keywords::FIRST_STRIKE, 3),
        ("Faerie Squadron", Keywords::NONE, Keywords::FLYING, 4),
        ("Pouncing Kavu", Keywords::FIRST_STRIKE, Keywords::HASTE, 3),
    ] {
        let mut printed_cost = 0;
        for kicked in [false, true] {
            let mut g = scenario(P);
            let card = put(&mut g, P, name, Zone::Hand);
            act(&mut g, Action::AnnounceCast { card });
            apply_raw_and_index(&mut g, Action::ChooseKicker { pay: kicked });
            pay(&mut g);
            settle(&mut g);
            let spent = 48 - g.state.players[0].mana.into_iter().sum::<u32>();
            if kicked {
                assert_eq!(spent, printed_cost + kicker_cost, "{name}");
            } else {
                printed_cost = spent;
            }
            let expected = if kicked { base.union(bonus) } else { base };
            assert_eq!(g.keywords(card), expected, "{name}");
            assert_eq!(
                g.counter_count(card, CounterKind::PlusOne),
                if kicked { 2 } else { 0 },
                "{name}"
            );
            g.remove_all_counters(card);
            assert_eq!(g.keywords(card), expected, "{name}");
            g.move_object(card, Zone::Exile);
            g.move_object(card, Zone::Battlefield);
            assert_eq!(g.keywords(card), base, "{name}");
        }
    }
}
