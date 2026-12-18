//! Enchantments entering, looking at a private set of cards and checking a target twice.
use crate::support::*;
use crate::thb::{aim, branch};
use rustmage as _;
use rustmage_core::{cards::*, engine::*};
const P: Player = Player::P1;

fn resolve(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}

#[test]
fn each_enchantment_entry_adds_life_a_draw_and_both_kinds_of_growth() {
    let mut g = scenario(P);
    let wardens = put(&mut g, P, "Nexus Wardens", Zone::Battlefield);
    let champion = put(&mut g, P, "Setessan Champion", Zone::Battlefield);
    let skirmisher = put(&mut g, P, "Setessan Skirmisher", Zone::Battlefield);
    let life = g.state.players[P.index()].life;
    assert!(g.keywords(wardens).contains(Keywords::REACH));
    assert_eq!(stats(&g, wardens), (1, 4));
    let ordinary = put(&mut g, P, "Bear Cub", Zone::Hand);
    cast(&mut g, ordinary, None);
    settle(&mut g);
    let enemy = put(&mut g, P.other(), "Destiny Spinner", Zone::Hand);
    g.state.priority = P.other();
    g.state.active = P.other();
    cast(&mut g, enemy, None);
    settle(&mut g);
    g.state.priority = P;
    g.state.active = P;
    assert_eq!(g.hand_count(P), 0);
    assert_eq!(g.state.players[P.index()].life, life);
    for n in 1..=2 {
        let enchantment = put(&mut g, P, "Destiny Spinner", Zone::Hand);
        cast(&mut g, enchantment, None);
        resolve(&mut g);
        assert_eq!(g.state.ordering_triggers.len(), 3);
        while matches!(g.state.pending, Pending::OrderTriggers { .. }) {
            choose(&mut g, |a| matches!(a, Action::PutTrigger { .. }));
        }
        let mut left = g.clone();
        left.move_object(champion, Zone::Exile);
        settle(&mut left);
        assert_eq!(left.hand_count(P), n);
        assert_eq!(left.counter_count(champion, CounterKind::PlusOne), 0);
        settle(&mut g);
        assert_eq!(g.hand_count(P), n);
        assert_eq!(g.counter_count(champion, CounterKind::PlusOne), n as u64);
        assert_eq!(stats(&g, skirmisher), (2 + n as i128, 1 + n as i128));
    }
    assert_eq!(g.state.players[P.index()].life, life + 4);
    g.finish_cleanup();
    assert_eq!(stats(&g, champion), (3, 5));
    assert_eq!(stats(&g, skirmisher), (2, 1));
}

#[test]
fn wanderer_keeps_look_private_reveals_only_the_pick_and_bottoms_the_rest() {
    let mut g = scenario(P);
    let scout = put(&mut g, P, "Nessian Wanderer", Zone::Battlefield);
    assert_eq!(stats(&g, scout), (1, 3));
    let outside = put(&mut g, P, "Island", Zone::Library);
    let [first, creature, last] =
        ["Mountain", "Bear Cub", "Swamp"].map(|name| put(&mut g, P, name, Zone::Library));
    let spell = put(&mut g, P, "Destiny Spinner", Zone::Hand);
    cast(&mut g, spell, None);
    resolve(&mut g);
    resolve(&mut g);
    assert!(g.observe(P.other()).library_selection.is_none());
    let look = g.observe(P).library_selection.unwrap();
    assert_eq!(look.remaining.len(), 3);
    assert_eq!((look.minimum, look.maximum), (0, 1));
    for card in [outside, creature] {
        reject(&mut g, Action::SelectLibrary { card });
    }
    let mut decline = g.clone();
    branch(&mut decline, Action::FinishLibrarySelection);
    settle(&mut decline);
    for id in [first, creature, last] {
        assert!(decline.state.players[P.index()].library[..3].contains(&id));
    }
    assert_eq!(decline.hand_count(P), 0);
    branch(&mut g, Action::SelectLibrary { card: first });
    reject(&mut g, Action::SelectLibrary { card: last });
    branch(&mut g, Action::FinishLibrarySelection);
    settle(&mut g);
    assert!(
        g.observe(P.other())
            .known_hand
            .contains(&g.object_ref(first))
    );
    let library = &g.state.players[P.index()].library;
    assert_eq!(library.last(), Some(&outside));
    assert!(library[..2].contains(&last) && library[..2].contains(&creature));
}

#[test]
fn herald_can_target_itself_or_an_enchanted_ally_that_stays_enchanted() {
    let mut g = scenario(P);
    let herald = put(&mut g, P, "Nyx Herald", Zone::Battlefield);
    let ally = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let other = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    let enemy = put(&mut g, P.other(), "Destiny Spinner", Zone::Battlefield);
    let aura = put(&mut g, P, "Pacifism", Zone::Hand);
    cast(&mut g, aura, Some(Target::Card(ally)));
    settle(&mut g);
    let mut away = g.clone();
    away.state.active = P.other();
    away.begin_step(Step::BeginCombat);
    away.prepare_triggers();
    assert!(away.state.stack.is_empty());
    assert_eq!(away.state.pending, Pending::Priority);
    g.begin_step(Step::BeginCombat);
    g.prepare_triggers();
    reject(&mut g, Action::FinishTargets);
    for id in [other, enemy, aura] {
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(id),
            },
        );
    }
    let mut own = g.clone();
    aim(&mut own, Target::Card(herald));
    settle(&mut own);
    assert_eq!(stats(&own, herald), (3, 4));
    assert!(own.keywords(herald).contains(Keywords::TRAMPLE));
    aim(&mut g, Target::Card(ally));
    let mut gone = g.clone();
    gone.move_object(aura, Zone::Exile);
    settle(&mut gone);
    assert_eq!(stats(&gone, ally), (2, 2));
    assert!(!gone.keywords(ally).contains(Keywords::TRAMPLE));
    settle(&mut g);
    assert_eq!(stats(&g, ally), (3, 3));
    assert!(g.keywords(ally).contains(Keywords::TRAMPLE));
    g.finish_cleanup();
    assert_eq!(stats(&g, ally), (2, 2));
    assert!(!g.keywords(ally).contains(Keywords::TRAMPLE));
}
