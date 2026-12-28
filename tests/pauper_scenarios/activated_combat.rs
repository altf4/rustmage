use crate::support::*;
use rustmage_core::{cards::*, engine::*};
const P: Player = Player::P0;

use super::keywords::pay_activation;
use crate::flows::{
    advance, announce_activation, apply_raw_and_index, attack, choose_targets, start_step,
};
const Q: Player = Player::P1;

fn blockers(g: &mut Game, attacker: CardId) {
    attack(g, attacker);
    advance(g, |game| game.state.pending == Pending::Blockers);
}

#[test]
fn discard_to_allow_only_artifacts_or_red_creatures_to_block() {
    let mut g = scenario(P);
    let id = put(&mut g, P, "Firefright Mage", Zone::Battlefield);
    let a = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    let b = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let legal = [
        put(&mut g, Q, "Ornithopter", Zone::Battlefield),
        put(&mut g, Q, "Goblin Piker", Zone::Battlefield),
    ];
    let s = put(&mut g, P, "Island", Zone::Hand);
    g.state.players[0].mana = [0, 0, 0, 1, 0, 1];
    announce_activation(&mut g, id, 0);
    choose_targets(&mut g, &[Target::Card(a)]);
    let object = g.object_ref(s);
    apply_raw_and_index(&mut g, Action::ChooseAdditionalCost { object });
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(s).zone, Zone::Graveyard);
    assert!(g.object_view(id).tapped);
    blockers(&mut g, a);
    reject(
        &mut g,
        Action::Block {
            blocker: b,
            attacker: a,
        },
    );
    for blocker in legal {
        act(
            &mut g,
            Action::Block {
                blocker,
                attacker: a,
            },
        );
    }
}

#[test]
fn sappers_destroy_exact_one_or_two_permanents_after_combat() {
    for slot in [0, 1] {
        let mut g = scenario(P);
        let id = put(&mut g, P, "Goblin Sappers", Zone::Battlefield);
        let a = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
        let b = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
        pay_activation(
            &mut g,
            id,
            slot,
            [0, 0, 0, if slot == 0 { 2 } else { 4 }, 0, 0],
            Some(Target::Card(a)),
        );
        settle(&mut g);
        blockers(&mut g, a);
        reject(
            &mut g,
            Action::Block {
                blocker: b,
                attacker: a,
            },
        );
        act(&mut g, Action::FinishBlockers);
        advance(&mut g, |g| g.state.step == Step::EndCombat);
        assert!(g.on_battlefield(a));
        let mut blink = g.clone();
        blink.move_object(a, Zone::Exile);
        blink.move_object(a, Zone::Battlefield);
        settle(&mut blink);
        assert!(blink.on_battlefield(a));
        settle(&mut g);
        assert!(!g.on_battlefield(a));
        assert_eq!(g.on_battlefield(id), slot == 1);
        assert_eq!(g.state.players[1].life, 18);
    }
}

#[test]
fn all_available_blockers_are_required_and_unable_ones_are_excluded() {
    let mut g = scenario(P);
    let id = put(&mut g, P, "Mortipede", Zone::Battlefield);
    let blocked = [(); 2].map(|_| put(&mut g, Q, "Grizzly Bears", Zone::Battlefield));
    let tapped = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    g.tap_objects_as(Q, &[tapped]);
    pay_activation(&mut g, id, 0, [0, 0, 0, 0, 1, 2], None);
    settle(&mut g);
    blockers(&mut g, id);
    reject(
        &mut g,
        Action::Block {
            blocker: tapped,
            attacker: id,
        },
    );
    for blocker in blocked {
        reject(&mut g, Action::FinishBlockers);
        act(
            &mut g,
            Action::Block {
                blocker,
                attacker: id,
            },
        );
    }
    act(&mut g, Action::FinishBlockers);
}
#[test]
fn attacking_is_mandatory_and_blocking_requires_defender() {
    let mut g = scenario(P);
    let id = put(&mut g, P, "Sabertooth Alley Cat", Zone::Battlefield);
    let b = put(&mut g, Q, "Grizzly Bears", Zone::Battlefield);
    let wall = put(&mut g, Q, "Wall of Glare", Zone::Battlefield);
    pay_activation(&mut g, id, 0, [0, 0, 0, 1, 0, 1], None);
    settle(&mut g);
    advance(&mut g, |g| g.state.pending == Pending::Attackers);
    reject(&mut g, Action::FinishAttackers);
    blockers(&mut g, id);
    reject(
        &mut g,
        Action::Block {
            blocker: b,
            attacker: id,
        },
    );
    act(
        &mut g,
        Action::Block {
            blocker: wall,
            attacker: id,
        },
    );
}

#[test]
fn prevention_and_the_activators_untap_are_independent() {
    let mut g = scenario(P);
    let id = put(&mut g, P, "Samite Alchemist", Zone::Battlefield);
    let a = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    let b = put(&mut g, Q, "Grizzly Bears", Zone::Battlefield);
    pay_activation(&mut g, id, 0, [2, 0, 0, 0, 0, 0], Some(Target::Card(a)));
    settle(&mut g);
    assert!(g.object_view(a).tapped && g.object_view(id).tapped);
    let source = g.damage_source(b);
    for amount in [3, 2] {
        g.apply_damage_batch(&[DamageEvent {
            source,
            target: Target::Card(a),
            amount,
            preventable: true,
            combat: false,
        }]);
        g.advance_replacements(true);
    }
    assert_eq!(g.object_view(a).damage, 1);
    g.untap_active_player();
    assert!(g.object_view(a).tapped && !g.object_view(id).tapped);
    g.untap_active_player();
    assert!(!g.object_view(a).tapped);
}

#[test]
fn hold_only_a_flyer_blocked_by_the_vine() {
    let mut g = scenario(Q);
    let id = put(&mut g, P, "Whip Vine", Zone::Battlefield);
    let a = put(&mut g, Q, "Lantern Kami", Zone::Battlefield);
    let other = put(&mut g, Q, "Lantern Kami", Zone::Battlefield);
    assert!(
        g.keywords(id)
            .contains(Keywords::DEFENDER.union(Keywords::REACH))
    );
    blockers(&mut g, a);
    act(
        &mut g,
        Action::Block {
            blocker: id,
            attacker: a,
        },
    );
    act(&mut g, Action::FinishBlockers);
    act(&mut g, Action::Pass);
    announce_activation(&mut g, id, 0);
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(other),
        },
    );
    choose_targets(&mut g, &[Target::Card(a)]);
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(&mut g);
    }
    settle(&mut g);
    assert!(g.object_view(id).tapped);
    start_step(&mut g, Step::EndCombat);
    g.state.active = P;
    assert!(g.untap_active_player());
    for accept in [true, false] {
        let mut branch = g.clone();
        apply_raw_and_index(&mut branch, Action::ChooseOptional { accept });
        branch.state.active = Q;
        branch.untap_active_player();
        assert_eq!(branch.object_view(a).tapped, !accept);
    }
}
