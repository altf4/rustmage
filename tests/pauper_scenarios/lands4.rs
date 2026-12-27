//! Depletion mana is activated at priority before spending the resulting mana.
use crate::flows::apply_raw_and_index;
use crate::support::*;
use rustmage_core::{cards::*, engine::*};

#[test]
fn depletion_lands_sacrifice_only_after_the_last_counter_is_spent() {
    let p = Player::P0;
    for (name, production) in [
        ("Remote Farm", [2, 0, 0, 0, 0, 0]),
        ("Saprazzan Skerry", [0, 2, 0, 0, 0, 0]),
        ("Peat Bog", [0, 0, 2, 0, 0, 0]),
        ("Sandstone Needle", [0, 0, 0, 2, 0, 0]),
        ("Hickory Woodlot", [0, 0, 0, 0, 2, 0]),
    ] {
        let mut g = scenario(p);
        let card = put(&mut g, p, name, Zone::Hand);
        g.state.players[0].mana = [0; 6];
        apply_raw_and_index(&mut g, Action::PlayLand { card });
        assert!(g.object_view(card).tapped);
        assert_eq!(g.counter_count(card, CounterKind::Depletion), 2);
        let use_land = |counter_payment| Action::ActivateMana {
            card,
            ability: 0,
            payment: [0; 6],
            counter_payment,
            production,
        };
        let activate = use_land(Counters::of(CounterKind::Depletion, 1));
        reject(&mut g, activate.clone());
        g.untap_objects(&[card], untap_rules::UntapCause::Effect);
        reject(&mut g, use_land(Counters::default()));
        reject(&mut g, use_land(Counters::of(CounterKind::Depletion, 2)));
        apply_raw_and_index(&mut g, activate.clone());
        assert_eq!(g.state.players[0].mana, production);
        assert!(g.on_battlefield(card));
        assert!(g.object_view(card).tapped);
        assert_eq!(g.counter_count(card, CounterKind::Depletion), 1);
        let stone = put(&mut g, p, "Mind Stone", Zone::Hand);
        cast(&mut g, stone, None);
        settle(&mut g);
        assert_eq!(g.state.players[0].mana, [0; 6]);
        g.untap_objects(&[card], untap_rules::UntapCause::Effect);
        let mut empty = g.clone();
        empty.pay_counters(card, &Counters::of(CounterKind::Depletion, 1));
        assert!(empty.on_battlefield(card));
        reject(&mut empty, activate.clone());
        let mut protected = g.clone();
        protected.state.objects[card as usize].gained_keywords = Keywords::CANT_BE_SACRIFICED;
        apply_raw_and_index(&mut protected, activate.clone());
        assert!(protected.on_battlefield(card));
        assert_eq!(protected.state.players[0].mana, production);
        assert_eq!(protected.counter_count(card, CounterKind::Depletion), 0);
        apply_raw_and_index(&mut g, activate);
        assert_eq!(g.state.players[0].mana, production);
        assert_eq!(g.object_view(card).zone, Zone::Graveyard);
        assert_eq!(g.state.players[0].permanents_sacrificed_this_turn, 1);
        assert!(g.state.stack.is_empty());
        if name == "Hickory Woodlot" {
            let bear = put(&mut g, p, "Bear Cub", Zone::Hand);
            cast(&mut g, bear, None);
            settle(&mut g);
            assert!(g.on_battlefield(bear));
            assert_eq!(g.state.players[0].mana, [0; 6]);
        }
    }
}
