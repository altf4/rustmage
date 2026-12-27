//! Graveyard draw events, per-blocker subjects and linked zone changes.
use crate::flows::{TREASURE, advance, attack, resolve, tokens};
use crate::keywords::{pass_pair, triggered};
use crate::support::*;
use crate::triggered::play;
use rustmage_core::{cards::*, engine::*};
const P: Player = Player::P0;
const Q: Player = Player::P1;

#[test]
fn dawnfluke_can_save_three_damage_even_after_evoke() {
    let mut g = scenario(P);
    let card = put(&mut g, P, "Dawnfluke", Zone::Hand);
    assert!(
        g.object_view(card)
            .card
            .keywords()
            .contains(Keywords::FLASH)
    );
    act(&mut g, Action::AnnounceCast { card });
    let cost = g
        .observe(P)
        .cost_choices
        .into_iter()
        .find(|c| c.cost.generic == 0)
        .unwrap()
        .index;
    act(&mut g, Action::ChooseSpellCost { cost });
    act(
        &mut g,
        Action::PayCosts {
            payment: [1, 0, 0, 0, 0, 0],
        },
    );
    assert!(g.state.stack.last().unwrap().cast.unwrap().evoked);
    triggered(&mut g, &[Target::Player(P)]);
    assert_eq!(g.object_view(card).zone, Zone::Graveyard);
    for life in [20, 19] {
        let shock = put(&mut g, P, "Shock", Zone::Hand);
        cast(&mut g, shock, Some(Target::Player(P)));
        resolve(&mut g);
        assert_eq!(g.state.players[P.index()].life, life);
    }
}

#[test]
fn snacker_needs_draw_three_and_the_same_graveyard_object() {
    let mut g = scenario(P);
    let id = put(&mut g, P, "Sneaky Snacker", Zone::Graveyard);
    let theirs = put(&mut g, Q, "Sneaky Snacker", Zone::Graveyard);
    play(&mut g, "Divination");
    resolve(&mut g);
    assert_eq!(g.object_view(id).zone, Zone::Graveyard);
    play(&mut g, "Divination");
    pass_pair(&mut g);
    let mut stale = g.clone();
    stale.move_object(id, Zone::Hand);
    stale.move_object(id, Zone::Graveyard);
    resolve(&mut stale);
    assert_eq!(stale.object_view(id).zone, Zone::Graveyard);
    assert_eq!(g.state.stack.len(), 1);
    resolve(&mut g);
    assert!(g.on_battlefield(id) && g.object_view(id).tapped);
    assert!(g.keywords(id).contains(Keywords::FLYING));
    assert_eq!(g.object_view(theirs).zone, Zone::Graveyard);
}

#[test]
fn block_pairs_keep_the_exact_combat_counterpart() {
    for name in ["Aisling Leprechaun", "Dream Fighter", "Talruum Champion"] {
        for owner in [P, Q] {
            let mut g = scenario(P);
            let main = put(&mut g, owner, name, Zone::Battlefield);
            let other = put(&mut g, owner.other(), "Talruum Champion", Zone::Battlefield);
            let (attacker, blocker) = if owner == P {
                (main, other)
            } else {
                (other, main)
            };
            attack(&mut g, attacker);
            advance(&mut g, |g| g.state.pending == Pending::Blockers);
            act(&mut g, Action::Block { attacker, blocker });
            act(&mut g, Action::FinishBlockers);
            resolve(&mut g);
            match name {
                "Aisling Leprechaun" => {
                    assert_eq!(g.object_view(other).colors, 16);
                    g.begin_step(Step::Cleanup);
                    g.finish_cleanup();
                    assert_eq!(g.object_view(other).colors, 16);
                    g.move_object(other, Zone::Hand);
                    assert_eq!(g.object_view(other).colors, 8);
                }
                "Dream Fighter" => {
                    for id in [main, other] {
                        assert!(g.object_view(id).phased_out);
                    }
                }
                _ => {
                    assert!(!g.keywords(other).contains(Keywords::FIRST_STRIKE));
                    g.begin_step(Step::Cleanup);
                    g.finish_cleanup();
                    assert!(g.keywords(other).contains(Keywords::FIRST_STRIKE));
                }
            }
        }
    }
}

#[test]
fn replicator_can_pay_to_copy_a_controlled_token() {
    let mut g = scenario(P);
    let hero = play(&mut g, "Contract Hero");
    resolve(&mut g);
    let treasure = tokens(&g, P, TREASURE)[0];
    play(&mut g, "Dutiful Replicator");
    pass_pair(&mut g);
    pass_pair(&mut g);
    let mut skip = g.clone();
    act(&mut skip, Action::DeclineResolutionMana);
    resolve(&mut skip);
    assert_eq!(tokens(&skip, P, TREASURE).len(), 1);
    act(
        &mut g,
        Action::PayResolutionMana {
            payment: [0, 0, 0, 0, 0, 1],
        },
    );
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(hero),
        },
    );
    triggered(&mut g, &[Target::Card(treasure)]);
    assert_eq!(tokens(&g, P, TREASURE).len(), 2);
}

#[test]
fn wormfangs_exile_without_targeting_then_return_on_departure() {
    for (name, chosen, invalid) in [
        ("Wormfang Newt", "Island", "Bear Cub"),
        ("Wormfang Drake", "Bear Cub", "Island"),
    ] {
        let mut g = scenario(P);
        let id = put(&mut g, P, chosen, Zone::Battlefield);
        let wrong = put(&mut g, P, invalid, Zone::Battlefield);
        let foe = put(&mut g, Q, chosen, Zone::Battlefield);
        let body = play(&mut g, name);
        pass_pair(&mut g);
        pass_pair(&mut g);
        for other in [wrong, foe, body] {
            let object = g.object_ref(other);
            reject(&mut g, Action::SelectResolutionExile { object });
        }
        if name == "Wormfang Drake" {
            let mut declined = g.clone();
            act(&mut declined, Action::DeclineEffectPayment);
            resolve(&mut declined);
            assert_eq!(declined.object_view(body).zone, Zone::Graveyard);
            assert!(declined.on_battlefield(id));
        }
        let object = g.object_ref(id);
        act(&mut g, Action::SelectResolutionExile { object });
        resolve(&mut g);
        assert!(g.on_battlefield(body));
        assert_eq!(g.object_view(id).zone, Zone::Exile);
        g.move_object(body, Zone::Graveyard);
        resolve(&mut g);
        assert!(g.on_battlefield(id));
        assert_eq!(g.object_view(id).controller, P);
    }
}
