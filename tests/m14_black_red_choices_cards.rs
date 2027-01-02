//! Private searches, hand revelation and the Swamps currently controlled.
use crate::{
    activation,
    flows::{attack, checkpoint},
    forks::{aim, branch},
    passes, pay_if_pending, pay_with,
    support::*,
    target_card,
};
use Player::{P0 as P, P1 as Q};
use Zone::{Battlefield, Command, Exile, Graveyard, Hand, Library};
use rustmage_core::{cards::*, engine::*};

fn finish_search(g: &mut Game, choice: Option<CardId>) {
    assert!(g.observe(P).search_choice.is_some());
    assert!(g.observe(Q).search_choice.is_none());
    assert!(g.observe(Q).actions.is_empty());
    let rng = g.state.rng;
    let n = g.library_card_count(P);
    if let Some(card) = choice {
        branch(g, Action::ChooseSearch { card });
    }
    if g.legal_actions().contains(&Action::FinishSearch) {
        branch(g, Action::FinishSearch);
    }
    settle(g);
    assert_ne!(g.state.rng, rng);
    assert_eq!(g.library_card_count(P), n - usize::from(choice.is_some()));
}

#[test]
fn witch_searches_privately_for_either_tapped_partner_and_the_newt_rechecks_the_witch() {
    let mut g = scenario(P);
    let witch = put(&mut g, P, "Bogbrew Witch", Hand);
    let newt = put(&mut g, P, "Festering Newt", Library);
    let pot = put(&mut g, P, "Bubbling Cauldron", Library);
    let wrong = put(&mut g, P, "Bogbrew Witch", Library);
    cast(&mut g, witch, None);
    settle(&mut g);
    assert_eq!(stats(&g, witch), (1, 3));
    reject(&mut g, activation(witch, 0));
    g.state.objects[witch as usize].summoning_sick = false;
    g.state.players[0].mana = [0, 0, 0, 0, 0, 1];
    reject(&mut g, activation(witch, 0));
    g.state.players[0].mana[5] = 2;
    branch(&mut g, activation(witch, 0));
    pay(&mut g);
    assert!(g.object_view(witch).tapped);
    assert_eq!(g.state.players[0].mana, [0; 6]);
    passes(&mut g);
    reject(&mut g, Action::ChooseSearch { card: wrong });
    let mut miss = g.clone();
    finish_search(&mut miss, None);
    for (hit, rest) in [(pot, newt), (newt, pot)] {
        let mut child = g.clone();
        finish_search(&mut child, Some(hit));
        assert!(child.on_battlefield(hit) && child.object_view(hit).tapped);
        assert_eq!(child.object_view(rest).zone, Library);
        assert_eq!(miss.object_view(hit).zone, Library);
    }
    finish_search(&mut g, Some(newt));
    let cauldron = put(&mut g, P, "Bubbling Cauldron", Battlefield);
    let victim = put(&mut g, Q, "Hill Giant", Battlefield);
    g.state.players[0].mana[5] = 1;
    act(&mut g, activation(cauldron, 1));
    pay_with(&mut g, newt);
    aim(&mut g, Target::Card(victim));
    let mut stolen = g.clone();
    stolen.change_controller(stolen.object_ref(witch), Q);
    settle(&mut stolen);
    assert_eq!(stats(&stolen, victim), (2, 2));
    settle(&mut g);
    assert_eq!(g.object_view(victim).zone, Graveyard);
    assert_eq!((g.state.players[0].life, g.state.players[1].life), (24, 16));
}

#[test]
fn lifebane_reveals_every_card_and_requires_one_eligible_exile_before_attacking() {
    let mut g = scenario(P);
    let source = put(&mut g, P, "Lifebane Zombie", Hand);
    let wrong = ["Giant Growth", "Sengir Vampire", "Plains"].map(|name| put(&mut g, Q, name, Hand));
    cast(&mut g, source, None);
    checkpoint(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(Q),
        },
    );
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(P),
        },
    );
    aim(&mut g, Target::Player(Q));
    let mut miss = g.clone();
    settle(&mut miss);
    for id in wrong {
        assert!(miss.observe(P).known_hand.contains(&miss.object_ref(id)));
        assert_eq!(miss.object_view(id).zone, Hand);
    }
    let legal =
        ["Bear Cub", "Serra Angel", "Wilt-Leaf Liege"].map(|name| put(&mut g, Q, name, Hand));
    assert!(g.observe(P).known_hand.is_empty());
    passes(&mut g);
    for viewer in [P, Q] {
        let visible = g.observe(viewer).known_hand;
        for id in wrong.into_iter().chain(legal) {
            assert!(visible.contains(&g.object_ref(id)));
        }
    }
    assert!(g.observe(Q).hand_choice.is_none());
    let choice = g.observe(P).hand_choice.unwrap();
    assert_eq!(choice.candidates, legal.map(|id| g.object_ref(id)));
    assert!(!choice.optional);
    reject(&mut g, Action::ChooseHandCard { object: None });
    for id in wrong {
        let object = Some(g.object_ref(id));
        reject(&mut g, Action::ChooseHandCard { object });
    }
    for id in legal {
        let mut child = g.clone();
        let object = Some(g.object_ref(id));
        branch(&mut child, Action::ChooseHandCard { object });
        child.move_object(source, Graveyard);
        settle(&mut child);
        assert_eq!(child.object_view(id).zone, Exile);
        assert_eq!(child.hand_count(Q), 5);
    }

    miss.state.objects[source as usize].summoning_sick = false;
    let green = put(&mut miss, Q, "Bear Cub", Battlefield);
    let black = put(&mut miss, Q, "Child of Night", Battlefield);
    attack(&mut miss, source);
    passes(&mut miss);
    reject(
        &mut miss,
        Action::Block {
            blocker: green,
            attacker: source,
        },
    );
    branch(
        &mut miss,
        Action::Block {
            blocker: black,
            attacker: source,
        },
    );
}

fn liliana(g: &mut Game) -> CardId {
    let card = put(g, P, "Liliana of the Dark Realms", Hand);
    cast(g, card, None);
    settle(g);
    assert_eq!(g.counter_count(card, CounterKind::Loyalty), 3);
    reject(g, activation(card, 2));
    card
}

#[test]
fn liliana_reveals_a_swamp_but_chooses_the_sign_and_counts_swamps_only_on_resolution() {
    let mut g = scenario(P);
    let card = liliana(&mut g);
    let dual = put(&mut g, P, "Blood Crypt", Library);
    let basic = put(&mut g, P, "Swamp", Library);
    let wrong = put(&mut g, P, "Mountain", Library);
    let mut plus = g.clone();
    act(&mut plus, activation(card, 0));
    pay_if_pending(&mut plus);
    assert_eq!(plus.counter_count(card, CounterKind::Loyalty), 4);
    passes(&mut plus);
    reject(&mut plus, Action::ChooseSearch { card: wrong });
    for choice in [None, Some(dual), Some(basic)] {
        let mut child = plus.clone();
        finish_search(&mut child, choice);
        assert_eq!(
            child.observe(Q).known_hand,
            choice.map(|id| child.object_ref(id)).as_slice()
        );
        if let Some(id) = choice {
            assert_eq!(child.object_view(id).zone, Hand);
        }
        reject(&mut child, activation(card, 0));
    }

    let body = put(&mut g, Q, "Hill Giant", Battlefield);
    let land = put(&mut g, P, "Blood Crypt", Battlefield);
    let plain = put(&mut g, P, "Swamp", Battlefield);
    put(&mut g, Q, "Swamp", Battlefield);
    put(&mut g, P, "Forest", Battlefield);
    act(&mut g, activation(card, 1));
    reject(&mut g, target_card(land));
    aim(&mut g, Target::Card(body));
    pay_if_pending(&mut g);
    assert_eq!(g.object_view(card).zone, Graveyard);
    assert_eq!(g.state.pending, Pending::Priority);
    let mut stale = g.clone();
    stale.move_object(body, Exile);
    stale.move_object(body, Battlefield);
    settle(&mut stale);
    assert_eq!(stats(&stale, body), (3, 3));
    let mut zero = g.clone();
    for id in [land, plain] {
        zero.move_object(id, Exile);
    }
    settle(&mut zero);
    assert_eq!(stats(&zero, body), (3, 3));
    for (remove, delta) in [(false, 2), (true, 1)] {
        for accept in [true, false] {
            let mut child = g.clone();
            if remove {
                child.move_object(plain, Exile);
            }
            passes(&mut child);
            assert_eq!(child.actor(), Some(P));
            assert!(child.observe(Q).actions.is_empty());
            branch(&mut child, Action::ChooseOptional { accept });
            let size = if accept { 3 + delta } else { 3 - delta };
            child.move_object(land, Exile);
            assert_eq!(stats(&child, body), (size, size));
            child.finish_cleanup();
            assert_eq!(stats(&child, body), (3, 3));
        }
    }
}

#[test]
fn lilianas_emblem_grants_four_black_to_current_swamps_and_burning_earth_hits_once_per_nonbasic_tap()
 {
    let mut g = scenario(P);
    let walker = liliana(&mut g);
    let basic = put(&mut g, P, "Swamp", Battlefield);
    let wrong = put(&mut g, P, "Mountain", Battlefield);
    let opponent = put(&mut g, Q, "Watery Grave", Battlefield);
    g.add_counter(walker, CounterKind::Loyalty, 3);
    branch(&mut g, activation(walker, 2));
    pay_if_pending(&mut g);
    assert_eq!(g.object_view(walker).zone, Graveyard);
    let emblem = g.state.objects.len() as CardId;
    settle(&mut g);
    for viewer in [P, Q] {
        assert!(g.observe(viewer).objects.iter().any(|o| o.id == emblem
            && o.card == Card::from_catalogue_id(19958)
            && o.zone == Command
            && o.controller == P));
    }
    let earth = put(&mut g, P, "Burning Earth", Hand);
    cast(&mut g, earth, None);
    settle(&mut g);
    let late = put(&mut g, P, "Blood Crypt", Battlefield);
    let spell = put(&mut g, P, "Accursed Spirit", Hand);
    g.state.players[0].mana = [0; 6];
    let grantor = g.object_ref(emblem);
    let four = |source| Action::AnnounceGrantedManaTemplate {
        source,
        grantor,
        ability: 0,
        production: [0, 0, 4, 0, 0, 0],
    };
    for id in [wrong, opponent] {
        let action = four(g.object_ref(id));
        reject(&mut g, action);
    }
    let mut printed = g.clone();
    branch(&mut printed, Action::TapMana { card: basic });
    assert_eq!(printed.state.players[0].mana, [0, 0, 1, 0, 0, 0]);
    assert!(printed.state.stack.is_empty());

    let mut granted = g.clone();
    branch(&mut granted, four(g.object_ref(basic)));
    pay(&mut granted);
    assert_eq!(granted.state.players[0].mana, [0, 0, 4, 0, 0, 0]);
    assert!(granted.state.stack.is_empty());
    reject(&mut granted, Action::TapMana { card: basic });

    let mut theirs = g.clone();
    theirs.change_controller(theirs.object_ref(late), Q);
    act(&mut theirs, Action::Pass);
    reject(&mut theirs, four(g.object_ref(late)));
    branch(&mut theirs, Action::TapMana { card: opponent });
    settle(&mut theirs);
    assert_eq!(
        (theirs.state.players[0].life, theirs.state.players[1].life),
        (20, 19)
    );

    branch(&mut g, Action::AnnounceCast { card: spell });
    let action = four(g.object_ref(late));
    branch(&mut g, action);
    pay(&mut g);
    pay_if_pending(&mut g);
    assert_eq!(g.state.players[0].mana, [0; 6]);
    assert!(g.object_view(late).tapped);
    assert!(!g.object_view(basic).tapped);
    assert_eq!(g.state.stack.len(), 2);
    let trigger = &g.state.stack[1];
    assert_eq!(trigger.event_player, Some(P));
    assert_eq!(trigger.source.unwrap().object, g.object_ref(earth));
    assert_eq!(
        trigger.event_object.as_ref().unwrap().object,
        g.object_ref(late)
    );
    passes(&mut g);
    assert_eq!(g.state.players[0].life, 19);
    assert!(!g.on_battlefield(spell));
    settle(&mut g);
    assert!(g.on_battlefield(spell));
    assert_eq!(g.state.players[0].life, 19);
}
