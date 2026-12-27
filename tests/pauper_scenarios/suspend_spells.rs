//! Noncreature suspend uses the normal cast and target selection after the final tick.
use crate::flows::{
    advance, apply_raw_and_index, choose_targets, choose_when_ready, resolve, start_step,
};
use crate::support::*;
use rustmage_core::{cards::CounterKind, engine::*};
const P: Player = Player::P0;
const Q: Player = Player::P1;

#[test]
fn noncreature_suspend_matches_normal_casting_and_defers_targets() {
    for (name, ticks, payment) in [
        ("Mindstab", 4, [0, 0, 1, 0, 0, 0]),
        ("Plunder", 4, [0, 0, 0, 1, 0, 1]),
        ("Rift Bolt", 1, [0, 0, 0, 1, 0, 0]),
        ("Search for Tomorrow", 2, [0, 0, 0, 0, 1, 0]),
        ("Petrified Plating", 2, [0, 0, 0, 0, 1, 0]),
    ] {
        for suspended in [false, true] {
            let mut g = scenario(P);
            let source = put(&mut g, P, name, Zone::Hand);
            if suspended {
                let object = g.object_ref(source);
                g.state.players[0].mana = payment;
                apply_raw_and_index(&mut g, Action::AnnounceSuspend { object });
                assert!(g.observe(Q).plot_payment.is_none());
                apply_raw_and_index(&mut g, Action::PaySuspend { payment });
                assert_eq!(g.object_view(source).zone, Zone::Exile, "{name}");
                assert_eq!(g.state.players[0].mana, [0; 6]);
                assert_eq!(g.counter_count(source, CounterKind::Time), ticks);
                assert_eq!(g.state.players[0].spells_cast_this_turn, 0);
                for remaining in (1..ticks).rev() {
                    start_step(&mut g, Step::Upkeep);
                    resolve(&mut g);
                    assert_eq!(g.counter_count(source, CounterKind::Time), remaining);
                }
            }
            // The target need not exist at the time of the special action.
            let unit = put(&mut g, Q, "Grizzly Bears", Zone::Battlefield);
            let artifact = put(&mut g, Q, "Manalith", Zone::Battlefield);
            let land = put(&mut g, P, "Island", Zone::Library);
            let cards =
                ["Forest", "Hill Giant", "Shock", "Plains"].map(|n| put(&mut g, Q, n, Zone::Hand));
            let target = match name {
                "Petrified Plating" => Some(Target::Card(unit)),
                "Plunder" => Some(Target::Card(artifact)),
                "Search for Tomorrow" => None,
                _ => Some(Target::Player(Q)),
            };
            if suspended {
                start_step(&mut g, Step::Upkeep);
                advance(&mut g, |g| {
                    matches!(g.state.pending, Pending::ResolutionCasts { .. })
                });
                assert_eq!(g.counter_count(source, CounterKind::Time), 0);
                let mut declined = g.clone();
                act(&mut declined, Action::FinishResolutionCasts);
                resolve(&mut declined);
                assert_eq!(declined.object_view(source).zone, Zone::Exile);
                let object = g.object_ref(source);
                apply_raw_and_index(
                    &mut g,
                    Action::CastExiledDuringResolution {
                        object,
                        face: CastFace::Normal,
                    },
                );
                choose_targets(&mut g, &target.into_iter().collect::<Vec<_>>());
                pay(&mut g);
                act(&mut g, Action::FinishResolutionCasts);
                assert_eq!(g.state.players[0].mana, [0; 6]);
            } else {
                cast(&mut g, source, target);
            }
            match name {
                "Search for Tomorrow" => {
                    choose_when_ready(&mut g, Action::ChooseSearch { card: land });
                    if g.legal_actions().contains(&Action::FinishSearch) {
                        act(&mut g, Action::FinishSearch);
                    }
                }
                "Mindstab" => {
                    for &card in &cards[..3] {
                        choose_when_ready(&mut g, Action::Discard { card });
                    }
                }
                _ => {}
            }
            settle(&mut g);
            assert_eq!(
                g.object_view(source).zone,
                if name == "Petrified Plating" {
                    Zone::Battlefield
                } else {
                    Zone::Graveyard
                }
            );
            match name {
                "Search for Tomorrow" => {
                    assert!(g.on_battlefield(land) && !g.object_view(land).tapped)
                }
                "Mindstab" => {
                    assert!(
                        cards[..3]
                            .iter()
                            .all(|&c| g.object_view(c).zone == Zone::Graveyard)
                    );
                    assert_eq!(g.object_view(cards[3]).zone, Zone::Hand);
                }
                "Plunder" => assert_eq!(g.object_view(artifact).zone, Zone::Graveyard),
                "Rift Bolt" => assert_eq!(g.state.players[1].life, 17),
                "Petrified Plating" => assert_eq!(stats(&g, unit), (4, 4)),
                _ => unreachable!(),
            }
        }
    }
}
