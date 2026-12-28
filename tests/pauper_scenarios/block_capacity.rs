use crate::support::*;
use rustmage_core::{cards::*, engine::*};
const P: Player = Player::P0;

use super::keywords::{pass_pair, pay_activation};
use crate::flows::{advance, apply_raw_and_index};
const Q: Player = Player::P1;
#[test]
fn block_many_distinct_attackers_with_or_without_a_finite_cap() {
    for (name, keyword, limit) in [
        ("Palace Guard", Keywords::NONE, 10),
        ("Wall of Glare", Keywords::DEFENDER, 10),
        ("Watcher in the Web", Keywords::REACH, 8),
    ] {
        let mut g = scenario(P);
        let blocker = put(&mut g, Q, name, Zone::Battlefield);
        assert_eq!(g.keywords(blocker), keyword);
        let attackers = [(); 10].map(|_| {
            put(
                &mut g,
                P,
                if limit == 8 {
                    "Lantern Kami"
                } else {
                    "Elite Vanguard"
                },
                Zone::Battlefield,
            )
        });
        advance(&mut g, |g| g.state.pending == Pending::Attackers);
        for card in attackers {
            act(&mut g, Action::Attack { card });
        }
        act(&mut g, Action::FinishAttackers);
        advance(&mut g, |g| g.state.pending == Pending::Blockers);
        for (i, attacker) in attackers.into_iter().enumerate() {
            let action = Action::Block { blocker, attacker };
            if i < limit {
                apply_raw_and_index(&mut g, action.clone());
            }
            reject(&mut g, action);
        }
        assert_eq!(g.observe(Q).blocks.len(), limit);
        assert!(g.observe(P).blocks.is_empty());
        act(&mut g, Action::FinishBlockers);
        assert_eq!(g.observe(P).blocks.len(), limit);
        assert_eq!(g.observe(Q).blocking, [blocker]);
    }
}
#[test]
fn temporary_blocks_add_to_each_other_and_expire_or_end_on_departure() {
    for name in ["Coastline Chimera", "Mounted Archers", "Valor Made Real"] {
        let mut g = scenario(P);
        let spell = name == "Valor Made Real";
        let id = put(
            &mut g,
            P,
            if spell { "Grizzly Bears" } else { name },
            Zone::Battlefield,
        );
        assert_eq!(g.blocker_capacity(id), 1);
        if spell {
            let s = put(&mut g, P, name, Zone::Hand);
            cast(&mut g, s, Some(Target::Card(id)));
            settle(&mut g);
            assert!(g.blocker_capacity(id) > 10);
        } else {
            let chimera = name == "Coastline Chimera";
            assert!(g.keywords(id).contains(if chimera {
                Keywords::FLYING
            } else {
                Keywords::REACH
            }));
            for extra in 1..=2 {
                pay_activation(
                    &mut g,
                    id,
                    0,
                    [1, 0, 0, 0, 0, if chimera { 1 } else { 0 }],
                    None,
                );
                settle(&mut g);
                assert_eq!(g.blocker_capacity(id), 1 + extra);
            }
        }
        let mut blink = g.clone();
        blink.move_object(id, Zone::Exile);
        blink.move_object(id, Zone::Battlefield);
        assert_eq!(blink.blocker_capacity(id), 1);
        g.state.step = Step::End;
        pass_pair(&mut g);
        assert_eq!(g.blocker_capacity(id), 1);
    }
}
#[test]
fn grant_five_colors_to_current_lands_and_preserve_their_printed_mana() {
    let mut g = scenario(P);
    let a = put(&mut g, P, "Mountain", Zone::Battlefield);
    let b = put(&mut g, Q, "Forest", Zone::Battlefield);
    let s = put(&mut g, P, "Divergent Growth", Zone::Hand);
    cast(&mut g, s, None);
    let grantor = g.object_ref(s);
    settle(&mut g);
    let c = put(&mut g, P, "Island", Zone::Battlefield);
    let menu = g.legal_actions();
    assert!(menu.contains(&Action::TapMana { card: a }));
    for i in 0..5 {
        let mut production = [0; 6];
        production[i] = 1;
        let tap = |card| Action::TapGrantedMana {
            card,
            grantor,
            production,
        };
        for id in [b, c] {
            assert!(!menu.contains(&tap(id)));
        }
        let mut branch = g.clone();
        apply_raw_and_index(&mut branch, tap(a));
        assert!(branch.object_view(a).tapped);
    }
}
#[test]
fn sacrificed_pilgrims_prevent_a_single_event_including_every_recipient() {
    for (name, dealer, kw) in [
        ("Pilgrim of Justice", "Hill Giant", Keywords::PROTECTION_RED),
        (
            "Pilgrim of Virtue",
            "Sengir Vampire",
            Keywords::PROTECTION_BLACK,
        ),
    ] {
        let mut g = scenario(P);
        let unit = put(&mut g, P, name, Zone::Battlefield);
        assert!(g.keywords(unit).contains(kw));
        let a = put(&mut g, Q, dealer, Zone::Battlefield);
        let b = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
        pay_activation(&mut g, unit, 0, [1, 0, 0, 0, 0, 0], None);
        assert_eq!(g.object_view(unit).zone, Zone::Graveyard);
        pass_pair(&mut g);
        let source = g.object_ref(a);
        apply_raw_and_index(&mut g, Action::ChooseDamageSource { source });
        let events =
            [Target::Player(P), Target::Player(Q), Target::Card(b)].map(|target| DamageEvent {
                source: g.damage_source(a),
                target,
                combat: false,
                preventable: true,
                amount: 1,
            });
        for k in 0..=1 {
            g.apply_damage_batch(&events);
            g.advance_replacements(true);
            assert_eq!(g.object_view(b).damage, k);
            assert_eq!(g.state.players[0].life, 20 - k);
            assert_eq!(g.state.players[1].life, 20 - k);
        }
    }
}
