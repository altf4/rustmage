use crate::{forks::branch, support::*};
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;

fn passes(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}

use crate::forks::aim;

#[test]
fn plea_reveals_zero_to_two_enchantments_then_shuffles_even_if_nothing_is_found() {
    let mut g = scenario(P);
    let far = put(&mut g, P, "Sunbond", Zone::Library);
    let creature = put(&mut g, P, "Ghostblade Eidolon", Zone::Library);
    let land = put(&mut g, P, "Plains", Zone::Library);
    let nonenchantment = put(&mut g, P, "Bear Cub", Zone::Library);
    let aura = put(&mut g, P, "Flight", Zone::Library);
    let spell = put(&mut g, P, "Plea for Guidance", Zone::Hand);
    put(&mut g, Q, "Aven Mindcensor", Zone::Battlefield);
    let before = g.state.players[0].library.clone();
    cast(&mut g, spell, None);
    passes(&mut g);
    assert!(g.observe(P).search_choice.is_some());
    assert!(g.observe(Q).search_choice.is_none());
    for card in [far, land, nonenchantment] {
        reject(&mut g, Action::ChooseSearch { card });
    }
    for count in 0..=2 {
        let mut child = g.clone();
        let choices = [creature, aura];
        for &card in &choices[..count] {
            branch(&mut child, Action::ChooseSearch { card });
            reject(&mut child, Action::ChooseSearch { card });
        }
        branch(&mut child, Action::FinishSearch);
        settle(&mut child);
        assert_ne!(child.state.players[0].library, before);
        for card in [creature, aura, far] {
            let chosen = choices[..count].contains(&card);
            assert_eq!(
                child.object_view(card).zone,
                if chosen { Zone::Hand } else { Zone::Library }
            );
            assert_eq!(
                child
                    .observe(Q)
                    .known_hand
                    .contains(&child.object_ref(card)),
                chosen
            );
        }
    }
}

#[test]
fn astronomer_privately_looks_three_before_the_spell_and_can_decline() {
    for short in [false, true] {
        let mut g = scenario(P);
        let astronomer = put(&mut g, P, "Meletis Astronomer", Zone::Battlefield);
        let spell = put(&mut g, P, "Mortal's Ardor", Zone::Hand);
        if short {
            for id in g.state.players[0].library.clone() {
                g.move_object(id, Zone::Exile);
            }
        }
        let aura = put(&mut g, P, "Flight", Zone::Library);
        let other = (!short).then(|| put(&mut g, P, "Bear Cub", Zone::Library));
        let eidolon = put(&mut g, P, "Flitterstep Eidolon", Zone::Library);
        cast(&mut g, spell, Some(Target::Card(astronomer)));
        assert_eq!(g.state.stack.len(), 2);
        passes(&mut g);
        assert_eq!(stats(&g, astronomer), (1, 3));
        assert!(g.observe(Q).library_selection.is_none());
        let top: Vec<_> = [Some(eidolon), other, Some(aura)]
            .into_iter()
            .flatten()
            .collect();
        assert_eq!(
            g.observe(P)
                .library_selection
                .unwrap()
                .remaining
                .iter()
                .map(|v| v.id)
                .collect::<Vec<_>>(),
            top
        );
        if let Some(card) = other {
            reject(&mut g, Action::SelectLibrary { card });
        }
        for choice in [None, Some(aura), Some(eidolon)] {
            let mut child = g.clone();
            if let Some(card) = choice {
                branch(&mut child, Action::SelectLibrary { card });
            }
            if child
                .legal_actions()
                .contains(&Action::FinishLibrarySelection)
            {
                branch(&mut child, Action::FinishLibrarySelection);
            }
            let mut rest: Vec<_> = top
                .iter()
                .copied()
                .filter(|id| Some(*id) != choice)
                .collect();
            rest.rotate_left(1);
            for &card in &rest {
                if child
                    .legal_actions()
                    .contains(&Action::OrderLibraryBottom { card })
                {
                    act(&mut child, Action::OrderLibraryBottom { card });
                }
            }
            settle(&mut child);
            rest.reverse();
            assert_eq!(&child.state.players[0].library[..rest.len()], &rest[..]);
            assert_eq!(stats(&child, astronomer), (2, 4));
            for &id in &top {
                assert_eq!(
                    child.observe(Q).known_hand.contains(&child.object_ref(id)),
                    Some(id) == choice
                );
            }
            assert_eq!(child.state.players[0].cards_drawn_this_turn, 0);
        }
    }
}

#[test]
fn sentinel_attack_targets_the_card_then_an_aura_enters_without_targeting_its_bearer() {
    let mut g = scenario(P);
    let card = put(&mut g, P, "Silent Sentinel", Zone::Battlefield);
    assert!(g.keywords(card).contains(Keywords::FLYING));
    let hexproof = put(&mut g, Q, "Tromokratis", Zone::Battlefield);
    let aura = put(&mut g, P, "Flight", Zone::Graveyard);
    let no_host = put(&mut g, P, "Ensoul Artifact", Zone::Graveyard);
    let eidolon = put(&mut g, P, "Ghostblade Eidolon", Zone::Graveyard);
    let foreign = put(&mut g, Q, "Flight", Zone::Graveyard);
    let other = put(&mut g, P, "Bear Cub", Zone::Graveyard);
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    act(&mut g, Action::Attack { card });
    act(&mut g, Action::FinishAttackers);
    for id in [foreign, other] {
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(id),
            },
        );
    }
    for target in [aura, no_host, eidolon] {
        let mut child = g.clone();
        aim(&mut child, Target::Card(target));
        let mut lost = child.clone();
        lost.move_object(target, Zone::Exile);
        settle(&mut lost);
        assert_eq!(lost.object_view(target).zone, Zone::Exile);
        passes(&mut child);
        if target == no_host {
            // The Aura is a legal target, but with no artifact it cannot enter.
            // CR 608.2d disallows choosing that impossible return.
            assert_eq!(child.state.pending, Pending::Priority);
            assert!(child.state.stack.is_empty());
            assert_eq!(child.object_view(no_host).zone, Zone::Graveyard);
            reject(&mut child, Action::ChooseOptional { accept: true });
            continue;
        }
        let mut decline = child.clone();
        act(&mut decline, Action::ChooseOptional { accept: false });
        settle(&mut decline);
        assert_eq!(decline.object_view(target).zone, Zone::Graveyard);
        branch(&mut child, Action::ChooseOptional { accept: true });
        if target == aura {
            let object = child.object_ref(hexproof);
            branch(&mut child, Action::ChooseAuraAttachment { object });
            assert_eq!(child.object_view(aura).attached_to, Some(object));
            assert!(child.keywords(hexproof).contains(Keywords::FLYING));
        }
        settle(&mut child);
        if target == eidolon {
            assert!(child.is_creature(eidolon));
            assert_eq!(child.object_view(eidolon).attached_to, None);
            assert!(child.keywords(eidolon).contains(Keywords::DOUBLE_STRIKE));
        }
        assert_eq!(child.object_view(target).zone, Zone::Battlefield);
    }
}

#[test]
fn insight_grants_the_bearers_controller_a_tap_cost_then_scry_before_drawing() {
    let mut g = scenario(P);
    let host = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let aura = put(&mut g, P, "Oracle's Insight", Zone::Hand);
    let second = put(&mut g, Q, "Island", Zone::Library);
    let top = put(&mut g, Q, "Mountain", Zone::Library);
    cast(&mut g, aura, Some(Target::Card(host)));
    settle(&mut g);
    let ability = Action::AnnounceAttachedAbility {
        grantor: g.object_ref(aura),
        ability: 0,
    };
    reject(&mut g, ability.clone());
    act(&mut g, Action::Pass);
    g.state.objects[host as usize].summoning_sick = true;
    reject(&mut g, ability.clone());
    g.state.objects[host as usize].summoning_sick = false;
    branch(&mut g, ability);
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(&mut g);
    }
    assert!(g.object_view(host).tapped && !g.object_view(aura).tapped);
    g.move_object(aura, Zone::Graveyard);
    passes(&mut g);
    assert_eq!(g.state.players[1].cards_drawn_this_turn, 0);
    for (destination, drawn) in [
        (LibraryDestination::Bottom, second),
        (LibraryDestination::Top, top),
    ] {
        let mut child = g.clone();
        branch(
            &mut child,
            Action::ArrangeLibrary {
                card: top,
                destination,
            },
        );
        settle(&mut child);
        assert_eq!(child.object_view(drawn).zone, Zone::Hand);
        assert_eq!(child.state.players[1].cards_drawn_this_turn, 1);
        assert!(
            !child
                .observe(P)
                .known_hand
                .contains(&child.object_ref(drawn))
        );
    }
}

#[test]
fn sunbond_uses_each_actual_gain_by_the_bearers_controller_even_after_removal() {
    let mut g = scenario(P);
    let host = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let aura = put(&mut g, P, "Sunbond", Zone::Hand);
    cast(&mut g, aura, Some(Target::Card(host)));
    settle(&mut g);
    let own = put(&mut g, P, "Revitalize", Zone::Hand);
    cast(&mut g, own, None);
    settle(&mut g);
    assert_eq!(stats(&g, host), (2, 2));
    for doubled in [false, true] {
        if doubled {
            put(&mut g, Q, "Alhammarret's Archive", Zone::Battlefield);
        }
        let gain = put(&mut g, Q, "Revitalize", Zone::Hand);
        act(&mut g, Action::Pass);
        cast(&mut g, gain, None);
        passes(&mut g);
        let trigger = g.state.stack.last().unwrap();
        assert_eq!(trigger.controller, Q);
        assert_eq!(trigger.source.unwrap().object, g.object_ref(host));
        assert_eq!(
            trigger.life_event.unwrap().amount,
            if doubled { 6 } else { 3 }
        );
        let mut blink = g.clone();
        blink.move_object(host, Zone::Exile);
        blink.move_object(host, Zone::Battlefield);
        settle(&mut blink);
        assert_eq!(blink.counter_count(host, CounterKind::PlusOne), 0);
        if doubled {
            g.move_object(aura, Zone::Graveyard);
        }
        settle(&mut g);
        assert_eq!(
            g.counter_count(host, CounterKind::PlusOne),
            if doubled { 9 } else { 3 }
        );
    }
}

#[test]
fn sunbond_sees_lifelink_even_when_the_life_total_drops() {
    let mut g = scenario(P);
    let first = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    let second = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    let blocker = put(&mut g, Q, "Aegis Turtle", Zone::Battlefield);
    let aura = put(&mut g, P, "Sunbond", Zone::Hand);
    cast(&mut g, aura, Some(Target::Card(blocker)));
    settle(&mut g);
    let trick = put(&mut g, P, "Mortal's Ardor", Zone::Hand);
    cast(&mut g, trick, Some(Target::Card(blocker)));
    settle(&mut g);
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    for card in [first, second] {
        act(&mut g, Action::Attack { card });
    }
    act(&mut g, Action::FinishAttackers);
    passes(&mut g);
    act(
        &mut g,
        Action::Block {
            attacker: first,
            blocker,
        },
    );
    act(&mut g, Action::FinishBlockers);
    passes(&mut g);
    assert_eq!(g.state.players[1].life, 18);
    settle(&mut g);
    assert_eq!(g.counter_count(blocker, CounterKind::PlusOne), 1);
    g.state.step = Step::End;
    g.give_priority();
    passes(&mut g);
    assert_eq!(stats(&g, blocker), (1, 6));
    assert!(!g.keywords(blocker).contains(Keywords::LIFELINK));
}
