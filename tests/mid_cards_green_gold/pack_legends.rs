use super::common::*;
use crate::support::*;
use rustmage_core::{cards::*, engine::*};

// MID 231,-231,246,-246
#[test]
fn kessig_retains_only_its_attack_mana_and_tovolar_draws_for_each_wolf_dealer_on_both_faces() {
    let p = Player::P0;
    for night in [false, true] {
        let mut g = scenario(p);
        let leader = enter(&mut g, "Tovolar, Dire Overlord");
        let kessig = enter(&mut g, "Kessig Naturalist");
        let wolf = put(&mut g, p, "Snarling Wolf", Zone::Battlefield);
        if night {
            step(&mut g, Step::Upkeep);
            for _ in 0..12 {
                if g.legal_actions().contains(&Action::FinishEffectChoice) {
                    act(&mut g, Action::FinishEffectChoice);
                } else if g.state.stack.is_empty() && g.state.pending == Pending::Priority {
                    break;
                } else {
                    choose(&mut g, |a| {
                        matches!(a, Action::Pass | Action::PutTrigger { .. })
                    });
                }
            }
            assert_eq!(g.observe(p).day_night, Some(DayNight::Night));
            assert_eq!(g.object_view(leader).name, "Tovolar, the Midnight Scourge");
            assert_eq!(g.object_view(kessig).name, "Lord of the Ulvenwald");
            assert_eq!(stats(&g, wolf), (2, 2));
            assert_eq!(stats(&g, leader), (5, 5));
            act(
                &mut g,
                Action::AnnounceActivate {
                    card: leader,
                    ability: 0,
                    counter_payment: Counters::default(),
                },
            );
            act(&mut g, Action::ChooseX { value: 2 });
            act(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Card(wolf),
                },
            );
            pay(&mut g);
            finish(&mut g);
            assert_eq!(stats(&g, wolf), (4, 2));
            assert!(g.keywords(wolf).contains(Keywords::TRAMPLE));
        } else {
            assert_eq!(stats(&g, wolf), (1, 1));
        }
        g.state.players[p.index()].mana = [0; 6];
        attackers(&mut g, &[wolf, kessig]);
        let color = [0, 0, 0, 1, 0, 0];
        select(&mut g, Action::ChooseMana { production: color });
        finish(&mut g);
        assert_eq!(g.state.players[p.index()].mana, color);
        resolve_one(&mut g);
        act(&mut g, Action::FinishBlockers);
        resolve_one(&mut g);
        finish(&mut g);
        assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 2);
        assert_eq!(g.state.players[p.index()].mana, color);
        g.finish_cleanup();
        assert_eq!(g.state.players[p.index()].mana, [0; 6]);
    }
}
