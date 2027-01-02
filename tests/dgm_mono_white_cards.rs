use crate::{
    flows::{advance, attack},
    forks::branch,
    passes,
    support::*,
    target_card,
};
use Player::{P0 as P, P1 as Q};
use Zone::{Battlefield, Graveyard, Hand};
use rustmage_core::{cards::*, engine::*};

#[test]
fn scion_populates_its_bird_only_from_hand_and_wake_copies_the_unmodified_token() {
    let mut g = scenario(P);
    let scion = put(&mut g, P, "Scion of Vitu-Ghazi", Hand);
    let wake = put(&mut g, P, "Wake the Reflections", Hand);
    let mut empty = g.clone();
    cast(&mut empty, wake, None);
    settle(&mut empty);
    assert_eq!(empty.object_view(wake).zone, Graveyard);
    empty.move_object(scion, Battlefield);
    empty.prepare_triggers();
    assert!(empty.state.stack.is_empty());
    assert_eq!(empty.controlled_token_ids(P).count(), 0);

    cast(&mut g, scion, None);
    passes(&mut g);
    assert_eq!(stats(&g, scion), (4, 4));
    assert_eq!(g.state.stack.len(), 1);
    passes(&mut g);
    let pick = |g: &Game, id| Action::ChooseEffectObject {
        object: g.object_ref(id),
    };
    let bird = g.controlled_token_ids(P).next().unwrap();
    let wrong = pick(&g, scion);
    reject(&mut g, wrong);
    let choice = pick(&g, bird);
    branch(&mut g, choice);
    settle(&mut g);
    let flock: Vec<_> = g.controlled_token_ids(P).collect();
    assert_eq!(flock.len(), 2);
    for id in flock.iter().copied() {
        assert!(g.has_subtype(id, "Bird"));
        assert!(g.keywords(id).contains(Keywords::FLYING));
        assert_eq!(g.object_view(id).colors, colors::WHITE);
        assert_eq!(stats(&g, id), (1, 1));
    }
    let rival = *flock.iter().find(|&&id| id != bird).unwrap();
    g.record_control(g.object_ref(rival), Q, None);
    g.add_counter(bird, CounterKind::PlusOne, 2);
    g.state.objects[bird as usize].tapped = true;
    cast(&mut g, wake, None);
    assert!(g.state.stack.last().unwrap().targets.is_empty());
    passes(&mut g);
    let wrong = pick(&g, rival);
    reject(&mut g, wrong);
    let selected = pick(&g, bird);
    branch(&mut g, selected);
    settle(&mut g);
    let copy = g
        .controlled_token_ids(P)
        .find(|id| !flock.contains(id))
        .unwrap();
    assert_eq!(stats(&g, bird), (3, 3));
    assert_eq!(stats(&g, copy), (1, 1));
    assert!(g.has_subtype(copy, "Bird") && g.keywords(copy).contains(Keywords::FLYING));
    assert!(!g.object_view(copy).tapped);
}

#[test]
fn renounce_chooses_in_turn_order_then_sacrifices_both_multicolored_permanents() {
    let mut g = scenario(Q);
    let spell = put(&mut g, P, "Renounce the Guilds", Hand);
    let bear = put(&mut g, Q, "Bear Cub", Battlefield);
    let active = put(&mut g, Q, "Slippery Bogle", Battlefield);
    let spared = put(&mut g, Q, "Tithe Drinker", Battlefield);
    let own = put(&mut g, P, "Nivix Cyclops", Battlefield);
    act(&mut g, Action::Pass);
    cast(&mut g, spell, None);
    assert_eq!(g.state.stack.len(), 2);
    passes(&mut g);
    assert_eq!(stats(&g, own), (4, 4));
    passes(&mut g);
    assert_eq!(g.actor(), Some(Q));
    let sac = |g: &Game, id| Action::Sacrifice {
        object: g.object_ref(id),
    };
    for id in [bear, own] {
        let wrong = sac(&g, id);
        reject(&mut g, wrong);
    }
    let first = sac(&g, active);
    branch(&mut g, first);
    assert_eq!(g.actor(), Some(P));
    assert!(g.on_battlefield(active));
    let second = sac(&g, own);
    branch(&mut g, second);
    settle(&mut g);
    assert!(g.on_battlefield(spared) && g.on_battlefield(bear));
    assert_eq!(g.object_view(own).zone, Graveyard);
    assert_eq!(g.object_view(active).zone, Graveyard);
}

#[test]
fn lyev_decree_allows_zero_or_two_and_stops_combat_and_mana_until_the_next_turn() {
    let mut g = scenario(P);
    let spell = put(&mut g, P, "Lyev Decree", Hand);
    let ally = put(&mut g, P, "Hill Giant", Battlefield);
    let elf = put(&mut g, Q, "Llanowar Elves", Battlefield);
    let other = put(&mut g, Q, "Bear Cub", Battlefield);
    act(&mut g, Action::AnnounceCast { card: spell });
    reject(&mut g, target_card(ally));
    let mut none = g.clone();
    act(&mut none, Action::FinishTargets);
    pay(&mut none);
    settle(&mut none);
    assert_eq!(none.object_view(spell).zone, Graveyard);
    assert!(none.source_linked_effect_views().is_none());
    act(&mut g, target_card(elf));
    reject(&mut g, target_card(elf));
    branch(&mut g, target_card(other));
    pay(&mut g);
    let mut stale = g.clone();
    stale.move_object(other, Zone::Exile);
    stale.move_object(other, Battlefield);
    settle(&mut stale);
    assert!(
        stale
            .source_linked_effect_views()
            .unwrap()
            .iter()
            .all(|r| r.recipient == stale.object_ref(elf))
    );
    settle(&mut g);
    assert_eq!(g.source_linked_effect_views().unwrap().len(), 4);
    attack(&mut g, ally);
    advance(&mut g, |g| g.state.pending == Pending::Blockers);
    for blocker in [elf, other] {
        reject(
            &mut g,
            Action::Block {
                blocker,
                attacker: ally,
            },
        );
    }
    act(&mut g, Action::FinishBlockers);
    advance(&mut g, |g| {
        g.state.active == Q && g.state.pending == Pending::Priority
    });
    reject(&mut g, Action::TapMana { card: elf });
    advance(&mut g, |g| g.state.pending == Pending::Attackers);
    for card in [elf, other] {
        reject(&mut g, Action::Attack { card });
    }
    act(&mut g, Action::FinishAttackers);
    advance(&mut g, |g| {
        g.state.active == P && g.state.pending == Pending::Priority
    });
    act(&mut g, Action::Pass);
    branch(&mut g, Action::TapMana { card: elf });
}
