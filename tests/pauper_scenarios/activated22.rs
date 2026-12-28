//! Baku triggers, counter payments, target limits and exact effects.
use crate::flows::{apply_raw_and_index, choose_targets};
use crate::support::*;
use rustmage_core::{cards::*, engine::*};

#[test]
fn baku_trigger_on_spirit_and_arcane_spells_and_pay_exact_ki_costs() {
    let p = Player::P0;
    for name in [
        "Blademane Baku",
        "Quillmane Baku",
        "Skullmane Baku",
        "Waxmane Baku",
    ] {
        let mut g = scenario(p);
        let card = put(&mut g, p, name, Zone::Battlefield);
        let bear = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
        let giant = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
        let ordinary = put(&mut g, p, "Forest", Zone::Battlefield);
        let spell = put(&mut g, p, "Grizzly Bears", Zone::Hand);
        cast(&mut g, spell, None);
        settle(&mut g);
        assert_eq!(g.counter_count(card, CounterKind::Ki), 0);
        for (spell, accept, total) in [
            ("Reach Through Mists", false, 0),
            ("Reach Through Mists", true, 1),
            ("Blademane Baku", true, 2),
        ] {
            let id = put(&mut g, p, spell, Zone::Hand);
            cast(&mut g, id, None);
            assert_eq!(g.state.stack.len(), 2);
            act(&mut g, Action::Pass);
            act(&mut g, Action::Pass);
            apply_raw_and_index(&mut g, Action::ChooseOptional { accept });
            settle(&mut g);
            assert_eq!(g.counter_count(card, CounterKind::Ki), total);
        }
        g.state.players[0].mana = [0, 0, 0, 0, 0, 1];
        apply_raw_and_index(
            &mut g,
            Action::AnnounceActivate {
                card,
                ability: 0,
                counter_payment: Counters::default(),
            },
        );
        reject(&mut g, Action::ChooseSourceCounterAmount { amount: 3 });
        if name == "Quillmane Baku" {
            reject(&mut g, Action::ChooseSourceCounterAmount { amount: 1 });
        }
        apply_raw_and_index(&mut g, Action::ChooseSourceCounterAmount { amount: 2 });
        match name {
            "Blademane Baku" => {}
            "Quillmane Baku" => {
                reject(
                    &mut g,
                    Action::ChooseTarget {
                        target: Target::Card(giant),
                    },
                );
                choose_targets(&mut g, &[Target::Card(bear)]);
            }
            "Skullmane Baku" => choose_targets(&mut g, &[Target::Card(giant)]),
            _ => {
                reject(
                    &mut g,
                    Action::ChooseTarget {
                        target: Target::Card(ordinary),
                    },
                );
                choose_targets(&mut g, &[Target::Card(bear), Target::Card(giant)]);
            }
        }
        assert_eq!(g.counter_count(card, CounterKind::Ki), 2);
        apply_raw_and_index(
            &mut g,
            Action::PayCosts {
                payment: [0, 0, 0, 0, 0, 1],
            },
        );
        assert_eq!(g.counter_count(card, CounterKind::Ki), 0);
        assert_eq!(
            g.object_view(card).tapped,
            matches!(name, "Skullmane Baku" | "Quillmane Baku")
        );
        settle(&mut g);
        match name {
            "Blademane Baku" => assert_eq!(stats(&g, card), (5, 1)),
            "Quillmane Baku" => assert_eq!(g.object_view(bear).zone, Zone::Hand),
            "Skullmane Baku" => assert_eq!(stats(&g, giant), (1, 1)),
            _ => assert!(g.object_view(bear).tapped && g.object_view(giant).tapped),
        }
        g.begin_step(Step::Cleanup);
        g.finish_cleanup();
        assert_eq!(stats(&g, giant), (3, 3));
        if name == "Blademane Baku" {
            assert_eq!(stats(&g, card), (1, 1));
        }
    }
}
