//! Temporary protections affect targeting, blocking, and the choice on each rebound cast.
use crate::flows::{
    advance, apply_raw_and_index, attack, choose_targets, choose_when_ready, start_step,
};
use crate::support::*;
use rustmage_core::{cards::*, engine::*};
const P: Player = Player::P0;
const Q: Player = Player::P1;

#[test]
fn creature_protection_restricts_which_opponents_can_block() {
    for name in ["Crypsis", "Spare from Evil"] {
        let mut g = scenario(P);
        let spell = put(&mut g, P, name, Zone::Hand);
        let first = put(&mut g, P, "Hill Giant", Zone::Battlefield);
        let second = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
        let beast = put(&mut g, Q, "Grizzly Bears", Zone::Battlefield);
        let human = put(&mut g, Q, "Squire", Zone::Battlefield);
        let single = name == "Crypsis";
        if single {
            g.state.objects[first as usize].tapped = true;
            act(&mut g, Action::AnnounceCast { card: spell });
            reject(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Card(beast),
                },
            );
            choose_targets(&mut g, &[Target::Card(first)]);
            pay(&mut g);
        } else {
            cast(&mut g, spell, None);
        }
        settle(&mut g);
        assert!(!g.object_view(first).tapped);
        for attacker in [first, second] {
            let mut combat = g.clone();
            attack(&mut combat, attacker);
            advance(&mut combat, |g| g.state.pending == Pending::Blockers);
            let can_block = |blocker| {
                combat
                    .legal_actions()
                    .contains(&Action::Block { attacker, blocker })
            };
            assert_eq!(can_block(beast), single && attacker == second, "{name}");
            assert_eq!(can_block(human), !single || attacker == second, "{name}");
        }
    }
}
#[test]
fn protection_color_is_chosen_at_resolution_and_again_on_rebound() {
    for name in ["Stave Off", "Shelter", "Center Soul", "Emerge Unscathed"] {
        let mut g = scenario(P);
        let card = put(&mut g, P, name, Zone::Hand);
        let mine = put(&mut g, P, "Hill Giant", Zone::Battlefield);
        let second = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
        let theirs = put(&mut g, Q, "Grizzly Bears", Zone::Battlefield);
        let ours = name != "Stave Off";
        let target = if ours { mine } else { theirs };
        act(&mut g, Action::AnnounceCast { card });
        if ours {
            reject(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Card(theirs),
                },
            );
        }
        choose_targets(&mut g, &[Target::Card(target)]);
        pay(&mut g);
        choose_when_ready(
            &mut g,
            Action::ChooseResolutionColor {
                color: ChoiceColor::Red,
            },
        );
        settle(&mut g);
        assert!(g.keywords(target).contains(Keywords::PROTECTION_RED));
        assert_eq!(
            g.state.players[0].cards_drawn_this_turn,
            if name == "Shelter" { 1 } else { 0 }
        );
        let mut test = g.clone();
        let shock = put(&mut test, P, "Shock", Zone::Hand);
        act(&mut test, Action::AnnounceCast { card: shock });
        reject(
            &mut test,
            Action::ChooseTarget {
                target: Target::Card(target),
            },
        );
        let rebound = matches!(name, "Center Soul" | "Emerge Unscathed");
        assert_eq!(
            g.object_view(card).zone,
            if rebound {
                Zone::Exile
            } else {
                Zone::Graveyard
            }
        );
        g.finish_cleanup();
        assert!(!g.keywords(target).contains(Keywords::PROTECTION_RED));
        if rebound {
            g.state.active = P;
            start_step(&mut g, Step::Upkeep);
            advance(&mut g, |g| {
                matches!(g.state.pending, Pending::ResolutionCasts { .. })
            });
            let object = g.object_ref(card);
            apply_raw_and_index(
                &mut g,
                Action::CastExiledDuringResolution {
                    object,
                    face: CastFace::Normal,
                },
            );
            choose_targets(&mut g, &[Target::Card(second)]);
            if matches!(g.state.pending, Pending::PayCosts { .. }) {
                pay(&mut g);
            }
            if g.legal_actions().contains(&Action::FinishResolutionCasts) {
                act(&mut g, Action::FinishResolutionCasts);
            }
            choose_when_ready(
                &mut g,
                Action::ChooseResolutionColor {
                    color: ChoiceColor::Blue,
                },
            );
            settle(&mut g);
            assert_eq!(g.keywords(second), Keywords::PROTECTION_BLUE);
            assert_eq!(g.object_view(card).zone, Zone::Graveyard);
        }
    }
}
