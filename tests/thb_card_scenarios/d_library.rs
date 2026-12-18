//! Theros cards moving library cards into graveyards, including an opponent’s private partition.
use crate::flows::{self, start_step};
use crate::support::*;
use crate::thb::{aim, branch};
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

pub(super) const P: Player = Player::P0;
pub(super) const Q: Player = Player::P1;

pub(super) fn passes(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}

pub(super) fn play(g: &mut Game, name: &str, target: Option<Target>) -> CardId {
    let p = g.actor().unwrap();
    let id = put(g, p, name, Zone::Hand);
    cast(g, id, target);
    id
}

pub(super) fn target(card: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(card),
    }
}

pub(super) fn use_ability(g: &mut Game, card: CardId, ability: u16, targets: &[Target]) {
    if let Some(a)=g.legal_actions().into_iter().find(|a|matches!(a,Action::Activate{card:c,ability:i,target,..} if *c==card && *i==ability && target.as_slice()==targets)) {
        act(g,a);
    }else{
        flows::announce_activation(g,card,ability);
        flows::choose_targets(g,targets);
        if matches!(g.state.pending,Pending::PayCosts{..}) {pay(g);}
    }
}

#[test]
fn acolyte_can_recover_an_old_permanent_a_fresh_one_or_nothing_after_milling() {
    let mut g = scenario(P);
    let old = put(&mut g, P, "Island", Zone::Graveyard);
    let foreign = put(&mut g, Q, "Bear Cub", Zone::Graveyard);
    let below = g.top_library_card(P).unwrap();
    let fresh = put(&mut g, P, "Pacifism", Zone::Library);
    let instant = put(&mut g, P, "Opt", Zone::Library);
    let source = play(&mut g, "Acolyte of Affliction", None);
    passes(&mut g);
    assert_eq!(stats(&g, source), (2, 3));
    passes(&mut g);
    assert_eq!(g.top_library_card(P), Some(below));
    for id in [fresh, instant] {
        assert_eq!(g.object_view(id).zone, Zone::Graveyard);
    }
    let take = |id| Action::SelectGraveyardReturn {
        object: g.object_ref(id),
    };
    for id in [instant, foreign] {
        let mut child = g.clone();
        reject(&mut child, take(id));
    }
    for id in [fresh, old] {
        let mut child = g.clone();
        branch(&mut child, take(id));
        if child
            .legal_actions()
            .contains(&Action::FinishGraveyardReturn)
        {
            act(&mut child, Action::FinishGraveyardReturn);
        }
        settle(&mut child);
        assert_eq!(child.object_view(id).zone, Zone::Hand);
        assert_eq!(child.hand_count(P), 1);
    }
    act(&mut g, Action::FinishGraveyardReturn);
    settle(&mut g);
    assert_eq!(g.hand_count(P), 0);
}

#[test]
fn atris_targets_the_opponent_and_only_the_splitter_sees_hidden_cards() {
    use LibraryPile::{FaceDown, FaceUp};
    let mut g = scenario(P);
    let devourer = put(&mut g, P, "Devourer of Memory", Zone::Battlefield);
    let below = g.top_library_card(P).unwrap();
    let [a, b, c] = ["Opt", "Bear Cub", "Island"]
        .map(|name| put(&mut g, P, name, Zone::Library))
        .map(|id| g.object_ref(id));
    let source = play(&mut g, "Atris, Oracle of Half-Truths", None);
    passes(&mut g);
    assert_eq!(stats(&g, source), (3, 2));
    assert!(g.keywords(source).contains(Keywords::MENACE));
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(P),
        },
    );
    reject(&mut g, target(devourer));
    aim(&mut g, Target::Player(Q));
    passes(&mut g);
    let assign = |object, pile| Action::AssignLibraryPile { object, pile };
    assert_eq!(g.actor(), Some(Q));
    assert!(g.observe(P).library_piles.is_none());
    let split = g.observe(Q).library_piles.unwrap();
    assert_eq!(
        split
            .remaining
            .iter()
            .map(|o| o.reference)
            .collect::<Vec<_>>(),
        [c, b, a]
    );
    branch(&mut g, assign(c, FaceDown));
    reject(&mut g, assign(c, FaceUp));
    assert!(g.observe(P).library_piles.is_none());
    act(&mut g, assign(b, FaceDown));
    let mut empty = g.clone();
    act(&mut empty, assign(a, FaceDown));
    branch(&mut empty, Action::ChooseLibraryPile { pile: FaceUp });
    settle(&mut empty);
    assert_eq!(empty.hand_count(P), 0);
    assert_eq!(stats(&empty, devourer), (3, 2));
    for o in [a, b, c] {
        assert_eq!(empty.object_view(o.card).zone, Zone::Graveyard);
    }
    act(&mut g, assign(a, FaceUp));
    assert_eq!(g.actor(), Some(P));
    let private = g.observe(Q).library_piles.unwrap();
    let public = g.observe(P).library_piles.unwrap();
    assert!(public.face_down.is_none() && public.remaining.is_empty());
    assert_eq!(public.face_down_count, 2);
    assert_eq!(public.face_up[0].reference, a);
    assert_eq!(private.face_down.unwrap().len(), 2);
    for pile in [FaceUp, FaceDown] {
        let mut copy = g.clone();
        branch(&mut copy, Action::ChooseLibraryPile { pile });
        settle(&mut copy);
        for o in [a, b, c] {
            let kept = (o == a) == (pile == FaceUp);
            assert_eq!(
                copy.object_view(o.card).zone,
                if kept { Zone::Hand } else { Zone::Graveyard }
            );
        }
        assert_eq!(copy.top_library_card(P), Some(below));
        assert_eq!(stats(&copy, devourer), (3, 2));
        assert!(copy.keywords(devourer).contains(Keywords::CANT_BE_BLOCKED));
    }
}

#[test]
fn harpy_mills_both_libraries_once_and_devourer_only_observes_its_controllers_moves() {
    let mut g = scenario(P);
    let source = put(&mut g, P, "Devourer of Memory", Zone::Battlefield);
    let body = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let harpy = play(&mut g, "Mindwrack Harpy", None);
    settle(&mut g);
    assert_eq!(stats(&g, harpy), (3, 2));
    assert_eq!(g.object_view(harpy).kinds, 33);
    assert!(g.keywords(harpy).contains(Keywords::FLYING));
    let mut off = g.clone();
    off.state.active = Q;
    start_step(&mut off, Step::BeginCombat);
    assert!(off.state.stack.is_empty());
    start_step(&mut g, Step::BeginCombat);
    passes(&mut g);
    assert_eq!(g.state.stack.len(), 1);
    assert_eq!(stats(&g, source), (2, 1));
    settle(&mut g);
    for p in [P, Q] {
        assert_eq!(g.state.players[p.index()].library.len(), 5);
    }
    assert_eq!(stats(&g, source), (3, 2));
    assert!(!g.can_block_pair(body, source));
    g.state.players[0].mana = [0, 1, 1, 0, 0, 1];
    use_ability(&mut g, source, 0, &[]);
    assert_eq!(g.state.players[0].mana, [0; 6]);
    settle(&mut g);
    assert_eq!(g.state.players[0].library.len(), 4);
    assert_eq!(g.state.players[1].library.len(), 5);
    assert_eq!(stats(&g, source), (4, 3));
    g.finish_cleanup();
    assert_eq!(stats(&g, source), (2, 1));
    assert!(!g.keywords(source).contains(Keywords::CANT_BE_BLOCKED));
    // The blocker query requires its attacker to be on the active side.
    assert_eq!(g.state.active, Q);
    g.finish_cleanup();
    assert_eq!(g.state.active, P);
    assert!(g.can_block_pair(body, source));
}

#[test]
fn sphinx_mills_only_the_opponent_and_stops_at_the_bottom() {
    for extra in [0, 4] {
        let mut g = scenario(P);
        let own = put(&mut g, P, "Devourer of Memory", Zone::Battlefield);
        let opposing = put(&mut g, Q, "Devourer of Memory", Zone::Battlefield);
        for _ in 0..extra {
            put(&mut g, Q, "Opt", Zone::Library);
        }
        let original = g.state.players[Q.index()].library.clone();
        let sphinx = play(&mut g, "Sphinx Mindbreaker", None);
        settle(&mut g);
        assert_eq!(stats(&g, sphinx), (6, 6));
        assert!(g.keywords(sphinx).contains(Keywords::FLYING));
        assert_eq!(g.state.players[P.index()].library.len(), 8);
        assert_eq!(stats(&g, own), (2, 1));
        assert_eq!(stats(&g, opposing), (3, 2));
        let left = original.len().saturating_sub(10);
        assert_eq!(g.state.players[Q.index()].library[..], original[..left]);
        for &id in &original[left..] {
            assert_eq!(g.object_view(id).zone, Zone::Graveyard);
        }
        assert!(g.outcome().is_none());
    }
}
