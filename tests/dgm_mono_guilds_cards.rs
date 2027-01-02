use crate::{
    flows::{advance, attack},
    forks::branch,
    passes,
    support::*,
};
use Player::{P0 as P, P1 as Q};
use rustmage_core::{cards::*, engine::*};

#[test]
fn both_krasis_triggers_recheck_after_renegade_grows_the_other_creatures() {
    let mut g = scenario(P);
    let battering = put(&mut g, P, "Battering Krasis", Zone::Battlefield);
    let renegade = put(&mut g, P, "Renegade Krasis", Zone::Hand);
    let rival = put(&mut g, Q, "Wind Drake", Zone::Battlefield);
    g.add_counter(rival, CounterKind::PlusOne, 1);
    assert!(g.keywords(battering).contains(Keywords::TRAMPLE));
    assert_eq!(stats(&g, battering), (2, 1));
    cast(&mut g, renegade, None);
    settle(&mut g);
    assert_eq!(stats(&g, battering), (3, 2));
    assert_eq!(stats(&g, renegade), (3, 2));
    let drake = put(&mut g, P, "Rakdos Drake", Zone::Hand);
    cast(&mut g, drake, None);
    passes(&mut g);
    let mut ordinary = g.clone();
    branch(&mut ordinary, Action::ChooseEntryUnleash { counter: false });
    assert!(ordinary.state.stack.is_empty());
    assert_eq!(stats(&ordinary, drake), (1, 2));
    branch(&mut g, Action::ChooseEntryUnleash { counter: true });
    assert_eq!(stats(&g, drake), (2, 3));
    let orders: Vec<_> = g
        .legal_actions()
        .into_iter()
        .filter(|a| matches!(a, Action::PutTrigger { .. }))
        .collect();
    assert_eq!(orders.len(), 2);
    let mut outcomes = Vec::new();
    for action in orders {
        let mut b = g.clone();
        branch(&mut b, action);
        advance(&mut b, |b| b.state.pending == Pending::Priority);
        assert_eq!(b.state.stack.len(), 2);
        let top = b.state.stack.last().unwrap().source.unwrap().id;
        let mut gone = b.clone();
        gone.move_object(drake, Zone::Graveyard);
        settle(&mut gone);
        // The departed Drake stays 2/3 for both comparisons. A live Drake
        // grows alongside Battering Krasis and stays ahead on toughness.
        outcomes.push((top, stats(&gone, battering)));
        settle(&mut b);
        assert_eq!(stats(&b, battering), (5, 4));
        assert_eq!(stats(&b, renegade), (4, 3));
        assert_eq!(stats(&b, drake), (3, 4));
        assert_eq!(stats(&b, rival), (3, 3));
    }
    assert!(outcomes.contains(&(renegade, (4, 3))));
    assert!(outcomes.contains(&(battering, (5, 4))));
}

#[test]
fn drake_can_block_a_flier_only_while_it_has_no_plus_one_counters() {
    let mut g = scenario(P);
    let drake = put(&mut g, P, "Rakdos Drake", Zone::Hand);
    let attacker = put(&mut g, Q, "Wind Drake", Zone::Battlefield);
    cast(&mut g, drake, None);
    passes(&mut g);
    for counter in [false, true] {
        let mut b = g.clone();
        branch(&mut b, Action::ChooseEntryUnleash { counter });
        assert!(b.keywords(drake).contains(Keywords::FLYING));
        b.state.active = Q;
        b.state.priority = Q;
        attack(&mut b, attacker);
        advance(&mut b, |g| g.state.pending == Pending::Blockers);
        let block = Action::Block {
            blocker: drake,
            attacker,
        };
        if !counter {
            assert!(b.legal_actions().contains(&block));
            b.add_counter(drake, CounterKind::PlusOne, 1);
        }
        reject(&mut b, block.clone());
        b.set_counters(drake, Counters::default());
        branch(&mut b, block);
    }
}

#[test]
fn pontiff_and_tithe_drinker_offer_three_separate_extort_payments() {
    let mut g = scenario(P);
    let cleric = put(&mut g, P, "Pontiff of Blight", Zone::Battlefield);
    let drinker = put(&mut g, P, "Tithe Drinker", Zone::Battlefield);
    put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let spell = put(&mut g, P, "Ornithopter", Zone::Hand);
    cast(&mut g, spell, None);
    advance(&mut g, |g| g.state.pending == Pending::Priority);
    assert_eq!(g.state.stack.len(), 4);
    let mut triggered = g
        .state
        .stack
        .iter()
        .skip(1)
        .map(|item| item.source.unwrap().id)
        .collect::<Vec<_>>();
    triggered.sort_unstable();
    assert_eq!(triggered, [cleric, drinker, drinker]);
    g.move_object(cleric, Zone::Graveyard);
    g.state.players[0].mana = [1, 0, 1, 0, 0, 0];
    for action in [
        Action::PayResolutionMana {
            payment: [1, 0, 0, 0, 0, 0],
        },
        Action::DeclineResolutionMana,
        Action::PayResolutionMana {
            payment: [0, 0, 1, 0, 0, 0],
        },
    ] {
        passes(&mut g);
        branch(&mut g, action);
    }
    assert_eq!(g.state.players[0].mana, [0; 6]);
    assert_eq!((g.state.players[0].life, g.state.players[1].life), (22, 18));
    assert_eq!(g.object_view(spell).zone, Zone::Stack);
    settle(&mut g);
    assert_eq!(g.object_view(spell).zone, Zone::Battlefield);
}

#[test]
fn sinister_possession_follows_the_controller_of_the_attacker_or_blocker() {
    for owner in [P, Q] {
        let mut g = scenario(P);
        let attacker = put(&mut g, P, "Bear Cub", Zone::Battlefield);
        let blocker = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
        let aura = put(&mut g, P, "Sinister Possession", Zone::Hand);
        let host = if owner == P { attacker } else { blocker };
        cast(&mut g, aura, Some(Target::Card(host)));
        settle(&mut g);
        assert_eq!(g.object_view(aura).attached_to, Some(g.object_ref(host)));
        attack(&mut g, attacker);
        if owner == Q {
            assert!(g.state.stack.is_empty());
            advance(&mut g, |g| g.state.pending == Pending::Blockers);
            act(&mut g, Action::Block { attacker, blocker });
            branch(&mut g, Action::FinishBlockers);
        }
        assert_eq!(g.state.stack.len(), 1);
        g.move_object(aura, Zone::Graveyard);
        settle(&mut g);
        assert_eq!(g.state.players[owner.index()].life, 18);
        assert_eq!(g.state.players[owner.other().index()].life, 20);
    }
}
