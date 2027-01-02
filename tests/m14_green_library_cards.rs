use crate::{
    activation,
    flows::{start_step, tokens},
    forks::branch,
    passes, pay_if_pending,
    support::*,
};
use Player::{P0 as P, P1 as Q};
use Zone::{Battlefield, Command, Exile, Graveyard, Hand, Library};
use rustmage_core::{cards::*, engine::*};

fn garruk(g: &mut Game) -> CardId {
    let walker = put(g, P, "Garruk, Caller of Beasts", Hand);
    cast(g, walker, None);
    settle(g);
    assert_eq!(g.counter_count(walker, CounterKind::Loyalty), 4);
    reject(g, activation(walker, 2));
    walker
}

#[test]
fn garruk_reveals_five_takes_every_creature_and_orders_the_other_cards() {
    for short in [false, true] {
        let mut g = scenario(P);
        let walker = garruk(&mut g);
        if short {
            while let Some(card) = g.top_library_card(P) {
                g.move_object(card, Graveyard);
            }
        }
        let rest = ["Island", "Shock"].map(|n| put(&mut g, P, n, Library));
        let count = if short { 1 } else { 3 };
        let chosen: Vec<_> = ["Hill Giant", "Kalonian Tusker", "Sliver Construct"]
            .into_iter()
            .take(count)
            .map(|n| put(&mut g, P, n, Library))
            .collect();
        branch(&mut g, activation(walker, 0));
        pay_if_pending(&mut g);
        assert_eq!(g.counter_count(walker, CounterKind::Loyalty), 5);
        passes(&mut g);
        for &card in &chosen {
            let action = Action::SelectLibrary { card };
            if g.legal_actions().contains(&action) {
                branch(&mut g, action);
            }
        }
        if g.legal_actions().contains(&Action::FinishLibrarySelection) {
            branch(&mut g, Action::FinishLibrarySelection);
        }
        for order in [rest, [rest[1], rest[0]]] {
            let mut child = g.clone();
            for &card in order.iter().rev() {
                branch(&mut child, Action::OrderLibraryBottom { card });
            }
            settle(&mut child);
            assert_eq!(&child.state.players[0].library[..2], &order);
            let reveals: Vec<_> = child
                .observe(Q)
                .zone_reveals
                .iter()
                .map(|r| r.card)
                .collect();
            let looked: Vec<_> = rest
                .iter()
                .chain(&chosen)
                .rev()
                .map(|&id| child.object_view(id).card)
                .collect();
            assert_eq!(reveals, looked);
            for &id in &chosen {
                assert_eq!(child.object_view(id).zone, Hand);
                assert!(child.observe(Q).known_hand.contains(&child.object_ref(id)));
            }
            reject(&mut child, activation(walker, 1));
        }
    }
}

#[test]
fn garruk_can_decline_or_deploy_a_green_multicolored_creature_without_casting() {
    let mut g = scenario(P);
    let walker = garruk(&mut g);
    let [creature, off_color, green_spell] =
        ["Wilt-Leaf Liege", "Hill Giant", "Giant Growth"].map(|n| put(&mut g, P, n, Hand));
    put(&mut g, P, "Primeval Bounty", Battlefield);
    g.state.players[0].mana = [0; 6];
    branch(&mut g, activation(walker, 1));
    pay_if_pending(&mut g);
    passes(&mut g);
    assert_eq!(g.counter_count(walker, CounterKind::Loyalty), 1);
    assert!(g.observe(Q).effect_choice.is_none());
    for id in [off_color, green_spell] {
        let object = g.object_ref(id);
        reject(&mut g, Action::PutHandPermanent { object });
    }
    let mut decline = g.clone();
    branch(&mut decline, Action::DeclineHandEntry);
    settle(&mut decline);
    assert_eq!(decline.object_view(creature).zone, Hand);
    let object = g.object_ref(creature);
    branch(&mut g, Action::PutHandPermanent { object });
    settle(&mut g);
    assert_eq!(g.object_view(creature).zone, Battlefield);
    assert_eq!(g.controlled_token_ids(P).count(), 0);
}

#[test]
fn emblem_can_decline_or_search_before_the_spell_even_if_the_walker_is_gone() {
    let mut g = scenario(P);
    let walker = garruk(&mut g);
    g.add_counter(walker, CounterKind::Loyalty, 3);
    branch(&mut g, activation(walker, 2));
    pay_if_pending(&mut g);
    assert_eq!(g.object_view(walker).zone, Graveyard);
    settle(&mut g);
    assert!(
        g.state
            .objects
            .iter()
            .any(|o| o.zone == Command && o.card == Card::from_catalogue_id(19959))
    );
    let land = put(&mut g, P, "Island", Library);
    let found = put(&mut g, P, "Kalonian Tusker", Library);
    let spell = put(&mut g, P, "Bear Cub", Hand);
    cast(&mut g, spell, None);
    assert_eq!(g.state.stack.len(), 2);
    passes(&mut g);
    let rng = g.state.rng;
    let mut decline = g.clone();
    branch(&mut decline, Action::ChooseOptional { accept: false });
    settle(&mut decline);
    assert_eq!(decline.state.rng, rng);
    assert_eq!(decline.object_view(found).zone, Library);
    branch(&mut g, Action::ChooseOptional { accept: true });
    assert!(g.observe(Q).search_choice.is_none());
    reject(&mut g, Action::ChooseSearch { card: land });
    for take in [false, true] {
        let mut child = g.clone();
        if take {
            branch(&mut child, Action::ChooseSearch { card: found });
        }
        if child.legal_actions().contains(&Action::FinishSearch) {
            branch(&mut child, Action::FinishSearch);
        }
        assert_ne!(child.state.rng, rng);
        assert_eq!(child.state.stack.len(), 1);
        assert_eq!(child.object_view(spell).zone, Zone::Stack);
        assert_eq!(
            child.object_view(found).zone,
            if take { Battlefield } else { Library }
        );
        let cancel = put(&mut child, Q, "Cancel", Hand);
        act(&mut child, Action::Pass);
        cast(&mut child, cancel, Some(Target::Spell(spell)));
        settle(&mut child);
        assert_eq!(child.object_view(spell).zone, Graveyard);
        assert_eq!(
            child.object_view(found).zone,
            if take { Battlefield } else { Library }
        );
    }
}

#[test]
fn horde_reveals_the_top_without_granting_land_plays_or_free_mana() {
    for p in [P, Q] {
        let mut g = scenario(p);
        let horde = put(&mut g, p, "Garruk's Horde", Battlefield);
        assert_eq!(stats(&g, horde), (7, 7));
        assert!(g.keywords(horde).contains(Keywords::TRAMPLE));
        let land = put(&mut g, p, "Island", Library);
        reject(&mut g, Action::PlayLand { card: land });
        let instant = put(&mut g, p, "Shock", Library);
        reject(&mut g, Action::AnnounceCast { card: instant });
        let top = put(&mut g, p, "Kalonian Tusker", Library);
        let actor_view = g.observe(p).known_library_top[p.index()].unwrap();
        let opponent_view = g.observe(p.other()).known_library_top[p.index()].unwrap();
        assert_eq!(actor_view.object, g.object_ref(top));
        assert_eq!(opponent_view.object, RevealedLibraryCard::FACE_ONLY);
        assert_eq!(opponent_view.card, g.object_view(top).card);
        let cast_top = Action::AnnounceCast { card: top };
        let mut absent = g.clone();
        absent.move_object(horde, Exile);
        reject(&mut absent, cast_top.clone());
        g.state.players[p.index()].mana = [0, 0, 0, 0, 1, 1];
        reject(&mut g, cast_top.clone());
        g.state.players[p.index()].mana = [0, 0, 0, 0, 2, 0];
        branch(&mut g, cast_top);
        assert_ne!(
            g.observe(p.other()).known_library_top[p.index()].map(|row| row.card),
            Some(g.object_view(instant).card)
        );
        pay(&mut g);
        assert_eq!(g.state.players[p.index()].mana, [0; 6]);
        assert_eq!(
            g.observe(p.other()).known_library_top[p.index()]
                .unwrap()
                .card,
            g.object_view(instant).card
        );
        settle(&mut g);
        assert_eq!(stats(&g, top), (3, 3));
    }
}

#[test]
fn wilds_keeps_a_miss_and_a_declined_land_equally_private() {
    let mut public = None;
    for name in ["Shock", "Forest"] {
        let mut g = scenario(P);
        put(&mut g, P, "Into the Wilds", Battlefield);
        let top = put(&mut g, P, name, Library);
        start_step(&mut g, Step::Upkeep);
        passes(&mut g);
        let view = g
            .observe(P)
            .library_selection
            .expect("the controller always looks");
        assert_eq!(view.remaining[0].id, top);
        let before = serde_json::to_value(g.observe(Q)).unwrap();
        if name == "Shock" {
            reject(&mut g, Action::SelectLibrary { card: top });
        }
        branch(&mut g, Action::FinishLibrarySelection);
        settle(&mut g);
        assert_eq!(g.top_library_card(P), Some(top));
        assert_eq!(
            g.observe(P).known_library_top[0].unwrap().object,
            g.object_ref(top)
        );
        assert!(g.observe(Q).known_library_top[0].is_none());
        let trace = (before, serde_json::to_value(g.observe(Q)).unwrap());
        assert_eq!(&trace, public.get_or_insert_with(|| trace.clone()));
    }
}

#[test]
fn wilds_privately_leaves_or_deploys_the_top_land_without_spending_a_land_play() {
    let mut g = scenario(P);
    put(&mut g, P, "Into the Wilds", Battlefield);
    put(&mut g, P, "Sporemound", Battlefield);
    let top = put(&mut g, P, "Island", Library);
    let second = put(&mut g, P, "Plains", Hand);
    let mut enemy = g.clone();
    enemy.state.active = Q;
    start_step(&mut enemy, Step::Upkeep);
    assert!(enemy.state.stack.is_empty());
    start_step(&mut g, Step::Upkeep);
    passes(&mut g);
    let view = g.observe(P).library_selection.unwrap();
    assert!(!view.public && view.remaining.iter().any(|row| row.id == top));
    assert!(
        g.observe(Q)
            .library_selection
            .is_none_or(|v| v.remaining.is_empty())
    );
    let mut decline = g.clone();
    branch(&mut decline, Action::FinishLibrarySelection);
    settle(&mut decline);
    assert_eq!(decline.top_library_card(P), Some(top));
    crate::flows::advance(&mut decline, |g| g.state.step == Step::Draw);
    assert_eq!(decline.object_view(top).zone, Hand);
    branch(&mut g, Action::SelectLibrary { card: top });
    if g.legal_actions().contains(&Action::FinishLibrarySelection) {
        branch(&mut g, Action::FinishLibrarySelection);
    }
    settle(&mut g);
    assert_eq!(g.object_view(top).zone, Battlefield);
    assert!(!g.object_view(top).tapped);
    assert_eq!(g.controlled_token_ids(P).count(), 1);
    start_step(&mut g, Step::Main1);
    branch(&mut g, Action::PlayLand { card: second });
    settle(&mut g);
    assert_eq!(g.controlled_token_ids(P).count(), 2);
}

#[test]
fn howl_counts_forests_at_resolution_and_the_behemoth_tracks_land_control() {
    let mut g = scenario(P);
    let body = put(&mut g, P, "Woodborn Behemoth", Battlefield);
    let spell = put(&mut g, P, "Howl of the Night Pack", Hand);
    for _ in 0..6 {
        put(&mut g, P, "Plains", Battlefield);
    }
    let dual = put(&mut g, P, "Temple Garden", Battlefield);
    let basic = put(&mut g, Q, "Forest", Battlefield);
    put(&mut g, Q, "Forest", Battlefield);
    assert_eq!(stats(&g, body), (4, 4));
    assert!(!g.keywords(body).contains(Keywords::TRAMPLE));
    cast(&mut g, spell, None);
    for amount in 0..=2 {
        let mut child = g.clone();
        if amount == 0 {
            child.change_controller(child.object_ref(dual), Q);
        }
        if amount == 2 {
            child.change_controller(child.object_ref(basic), P);
        }
        settle(&mut child);
        let wolves = tokens(&child, P, Card::from_catalogue_id(5412));
        assert_eq!(wolves.len(), amount);
        for wolf in wolves {
            assert_eq!(stats(&child, wolf), (2, 2));
            let view = child.object_view(wolf);
            assert!(view.has_subtype("Wolf") && !view.tapped);
            assert_eq!(view.colors, colors::GREEN);
        }
        assert_eq!(
            stats(&child, body),
            if amount == 2 { (8, 8) } else { (4, 4) }
        );
        assert_eq!(
            child.keywords(body).contains(Keywords::TRAMPLE),
            amount == 2
        );
        if amount == 2 {
            child.change_controller(child.object_ref(basic), Q);
            assert_eq!(stats(&child, body), (4, 4));
            assert!(!child.keywords(body).contains(Keywords::TRAMPLE));
        }
    }
}
