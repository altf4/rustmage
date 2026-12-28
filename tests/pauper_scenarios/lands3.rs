use crate::flows::{advance, apply_raw_and_index, attack, choose_targets};
use crate::support::*;
use rustmage_core::{cards::*, engine::*};

#[test]
fn desert_taps_for_colorless_or_damages_an_attacker_during_end_of_combat() {
    let p = Player::P0;
    for active in [p, p.other()] {
        let mut g = scenario(active);
        let attacker = put(&mut g, active, "Bear Cub", Zone::Battlefield);
        let idle = put(&mut g, active, "Hill Giant", Zone::Battlefield);
        let card = put(&mut g, p, "Desert", Zone::Battlefield);
        if active == p {
            let mut mana = g.clone();
            mana.state.players[0].mana = [0; 6];
            let production = [0, 0, 0, 0, 0, 1];
            apply_raw_and_index(
                &mut mana,
                Action::ActivateMana {
                    card,
                    ability: 0,
                    payment: [0; 6],
                    counter_payment: Counters::default(),
                    production,
                },
            );
            assert!(mana.object_view(card).tapped);
            assert_eq!(mana.state.players[0].mana, production);
        }
        attack(&mut g, attacker);
        let start = Action::AnnounceActivate {
            card,
            ability: 1,
            counter_payment: Counters::default(),
        };
        advance(&mut g, |g| {
            g.state.step == Step::CombatDamage
                && g.state.pending == Pending::Priority
                && g.actor() == Some(p)
        });
        reject(&mut g, start.clone());
        advance(&mut g, |g| {
            g.state.step == Step::EndCombat
                && g.state.pending == Pending::Priority
                && g.actor() == Some(p)
        });
        apply_raw_and_index(&mut g, start);
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(idle),
            },
        );
        choose_targets(&mut g, &[Target::Card(attacker)]);
        if matches!(g.state.pending, Pending::PayCosts { .. }) {
            pay(&mut g);
        }
        assert!(g.object_view(card).tapped);
        settle(&mut g);
        assert_eq!(g.object_view(attacker).damage, 1);
        assert_eq!(g.object_view(idle).damage, 0);
    }
}
