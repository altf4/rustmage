//! Promotional cards, Planeswalker Deck cards and the Brawl exclusives.
use crate::common::*;

fn sacrifice(g: &mut Game, id: CardId) {
    let object = g.object_ref(id);
    branch(g, Action::Sacrifice { object });
}

#[test]
fn kenriths_five_abilities_keep_their_exact_costs_and_distinct_beneficiaries() {
    let mut g = scenario(P0);
    let king = put(&mut g, P0, "Kenrith, the Returned King", Zone::Hand);
    let opposing = put(&mut g, P1, "Hill Giant", Zone::Battlefield);
    let dead = put(&mut g, P1, "Grizzly Bears", Zone::Graveyard);
    cast(&mut g, king, None);
    settle(&mut g);
    assert_eq!(stats(&g, king), (5, 5));
    for (slot, aim_at, payment) in [
        (0, None, [0, 0, 0, 1, 0, 0]),
        (1, Some(Target::Card(opposing)), [0, 0, 0, 0, 1, 1]),
        (2, Some(Target::Player(P1)), [1, 0, 0, 0, 0, 2]),
        (3, Some(Target::Player(P1)), [0, 1, 0, 0, 0, 3]),
        (4, Some(Target::Card(dead)), [0, 0, 1, 0, 0, 4]),
    ] {
        g.state.players[0].mana = payment;
        branch(&mut g, activate(king, slot));
        if let Some(t) = aim_at {
            aim(&mut g, t);
        }
        branch(&mut g, Action::PayCosts { payment });
        assert_eq!(g.state.players[0].mana, [0; 6]);
        settle(&mut g);
    }
    let swift = Keywords::TRAMPLE.union(Keywords::HASTE);
    for id in [king, opposing] {
        assert!(g.keywords(id).contains(swift));
    }
    assert_eq!(stats(&g, opposing), (4, 4));
    assert_eq!(g.counter_count(opposing, CounterKind::PlusOne), 1);
    assert_eq!(life(&g), [20, 25]);
    assert_eq!(g.state.players[1].cards_drawn_this_turn, 1);
    assert_eq!(g.object_view(dead).controller, P1);
    assert!(g.on_battlefield(dead));
    assert!(!g.keywords(dead).intersects(swift));
    g.finish_cleanup();
    for id in [king, opposing] {
        assert!(!g.keywords(id).intersects(swift));
    }
}

const ROWAN: &str = "Rowan, Fearless Sparkmage";

fn loyalty(g: &mut Game, walker: CardId, ability: u16, ids: &[CardId]) {
    branch(g, activate(walker, ability));
    for &id in ids {
        act(g, target(id));
    }
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(g, Action::FinishTargets);
    }
    if g.state.announcing.is_some() {
        pay(g);
    }
}

#[test]
fn rowans_loyalty_costs_and_battleguard_track_the_live_walker() {
    let mut g = scenario(P0);
    let ally = put(&mut g, P0, "Rowan's Battleguard", Zone::Battlefield);
    let opposing = put(&mut g, P1, "Rowan's Battleguard", Zone::Battlefield);
    let other = put(&mut g, P1, "Bear Cub", Zone::Battlefield);
    assert_eq!(stats(&g, ally), (3, 3));
    assert!(g.keywords(ally).contains(Keywords::FIRST_STRIKE));
    let walker = put(&mut g, P0, ROWAN, Zone::Hand);
    cast(&mut g, walker, None);
    settle(&mut g);
    assert_eq!(g.counter_count(walker, CounterKind::Loyalty), 5);
    assert_eq!(stats(&g, ally), (6, 3));
    assert_eq!(stats(&g, opposing), (3, 3));
    reject(&mut g, activate(walker, 2));
    for n in 0..=1 {
        let mut plus = g.clone();
        loyalty(&mut plus, walker, 0, &[other][..n]);
        assert_eq!(plus.counter_count(walker, CounterKind::Loyalty), 6);
        settle(&mut plus);
        reject(&mut plus, activate(walker, 1));
        assert_eq!(stats(&plus, other), if n == 1 { (5, 2) } else { (2, 2) });
        assert_eq!(
            plus.keywords(other).contains(Keywords::FIRST_STRIKE),
            n == 1
        );
        plus.finish_cleanup();
        assert_eq!(stats(&plus, other), (2, 2));
        assert!(!plus.keywords(other).contains(Keywords::FIRST_STRIKE));
    }
    let mut minus = g.clone();
    loyalty(&mut minus, walker, 1, &[opposing, other]);
    assert_eq!(minus.counter_count(walker, CounterKind::Loyalty), 3);
    let mut partial = minus.clone();
    partial.move_object(other, Zone::Hand);
    partial.move_object(other, Zone::Battlefield);
    settle(&mut partial);
    assert!(partial.combat_restricted(opposing, false));
    assert_eq!(partial.object_view(opposing).damage, 1);
    assert!(!partial.combat_restricted(other, false));
    assert_eq!(partial.object_view(other).damage, 0);
    settle(&mut minus);
    for id in [other, opposing] {
        assert_eq!(minus.object_view(id).damage, 1);
        assert!(minus.combat_restricted(id, false));
    }
    minus.finish_cleanup();
    for id in [other, opposing] {
        assert!(!minus.combat_restricted(id, false));
    }
    g.add_counter(walker, CounterKind::Loyalty, 4);
    g.state.objects[opposing as usize].tapped = true;
    g.state.objects[ally as usize].tapped = true;
    loyalty(&mut g, walker, 2, &[]);
    settle(&mut g);
    assert_eq!(g.object_view(walker).zone, Zone::Graveyard);
    assert_eq!(stats(&g, ally), (3, 3));
    for id in [ally, opposing, other] {
        assert_eq!(g.object_view(id).controller, P0);
        assert!(!g.object_view(id).tapped);
        assert!(g.keywords(id).contains(Keywords::HASTE));
    }
    let later = put(&mut g, P1, "Hill Giant", Zone::Battlefield);
    assert_eq!(g.object_view(later).controller, P1);
    g.finish_cleanup();
    assert_eq!(g.object_view(opposing).controller, P1);
    assert!(!g.keywords(opposing).contains(Keywords::HASTE));
}

#[test]
fn stalwarts_can_decline_or_reveal_rowan_and_only_shuffle_when_the_library_was_searched() {
    let mut g = scenario(P1);
    let grave = put(&mut g, P1, ROWAN, Zone::Graveyard);
    let library_card = put(&mut g, P1, ROWAN, Zone::Library);
    let invalid = put(&mut g, P1, "Rowan's Battleguard", Zone::Graveyard);
    let stalwarts = put(&mut g, P1, "Rowan's Stalwarts", Zone::Hand);
    cast(&mut g, stalwarts, None);
    pass_pair(&mut g);
    pass_pair(&mut g);
    let rng = g.state.rng;
    for (library, graveyard, chosen) in [
        (false, false, None),
        (true, false, Some(library_card)),
        (false, true, Some(grave)),
        (true, true, Some(grave)),
    ] {
        let mut child = g.clone();
        branch(&mut child, Action::ChooseSearchZones { library, graveyard });
        reject(&mut child, Action::ChooseSearch { card: invalid });
        if let Some(card) = chosen {
            branch(&mut child, Action::ChooseSearch { card });
        }
        branch(&mut child, Action::FinishSearch);
        settle(&mut child);
        assert_eq!(child.state.rng != rng, library);
        if let Some(id) = chosen {
            assert_eq!(child.object_view(id).zone, Zone::Hand);
            assert!(child.observe(P0).known_hand.contains(&child.object_ref(id)));
        } else {
            assert_eq!(child.hand_count(P1), 0);
        }
    }
}

#[test]
fn chittering_witch_and_gluttonous_troll_count_opponents_then_pay_different_costs() {
    let mut g = scenario(P0);
    let land = put(&mut g, P0, "Forest", Zone::Battlefield);
    let witch = put(&mut g, P0, "Chittering Witch", Zone::Hand);
    let troll = put(&mut g, P0, "Gluttonous Troll", Zone::Hand);
    for card in [witch, troll] {
        cast(&mut g, card, None);
        settle(&mut g);
    }
    let generated = tokens(&g, P0);
    assert_eq!(generated.len(), 2);
    let rat = generated.iter().find(|o| o.has_subtype("Rat")).unwrap();
    let food = generated.iter().find(|o| o.has_subtype("Food")).unwrap();
    assert_eq!(rat.colors, 4);
    assert_eq!(stats(&g, rat.id), (1, 1));
    assert!(g.keywords(troll).contains(Keywords::TRAMPLE));
    branch(&mut g, activate(troll, 0));
    for invalid in [troll, land] {
        let object = g.object_ref(invalid);
        reject(&mut g, Action::ChooseAdditionalCost { object });
    }
    additional(&mut g, &[food.id]);
    settle(&mut g);
    assert_eq!(stats(&g, troll), (5, 5));
    let mut self_cost = g.clone();
    branch(&mut self_cost, activate(witch, 0));
    aim(&mut self_cost, Target::Card(troll));
    additional(&mut self_cost, &[witch]);
    settle(&mut self_cost);
    assert_eq!(self_cost.object_view(witch).zone, Zone::Graveyard);
    assert_eq!(stats(&self_cost, troll), (3, 3));
    let enemy = put(&mut g, P1, "Grizzly Bears", Zone::Battlefield);
    branch(&mut g, activate(witch, 0));
    aim(&mut g, Target::Card(enemy));
    additional(&mut g, &[rat.id]);
    settle(&mut g);
    assert_eq!(g.object_view(enemy).zone, Zone::Graveyard);
    g.finish_cleanup();
    assert_eq!(stats(&g, troll), (3, 3));
}

#[test]
fn taste_of_death_respects_each_players_decisions_and_creates_three_foods_even_on_an_empty_board() {
    for empty in [false, true] {
        let mut g = scenario(P0);
        let taste = put(&mut g, P0, "Taste of Death", Zone::Hand);
        let own = if empty {
            vec![]
        } else {
            (0..4)
                .map(|_| put(&mut g, P0, "Bear Cub", Zone::Battlefield))
                .collect()
        };
        let theirs = if empty {
            vec![]
        } else {
            (0..2)
                .map(|_| put(&mut g, P1, "Grizzly Bears", Zone::Battlefield))
                .collect()
        };
        cast(&mut g, taste, None);
        pass_pair(&mut g);
        if !empty {
            for &id in &own[..3] {
                assert_eq!(g.actor(), Some(P0));
                sacrifice(&mut g, id);
            }
            assert!(own.iter().all(|&id| g.on_battlefield(id)));
            for &id in &theirs {
                assert_eq!(g.actor(), Some(P1));
                sacrifice(&mut g, id);
            }
            assert!(g.on_battlefield(own[3]));
            for &id in own[..3].iter().chain(&theirs) {
                assert_eq!(g.object_view(id).zone, Zone::Graveyard);
            }
        }
        settle(&mut g);
        let foods = tokens(&g, P0);
        assert_eq!(foods.len(), 3);
        assert!(foods.iter().all(|t| t.has_subtype("Food")));
        assert!(tokens(&g, P1).is_empty());
    }
}

#[test]
fn skyblazer_flies_on_its_own_turn_and_can_also_boost_nonattackers() {
    let mut g = scenario(P1);
    let sky = put(&mut g, P1, "Embereth Skyblazer", Zone::Battlefield);
    let ally = put(&mut g, P1, "Hill Giant", Zone::Battlefield);
    let enemy = put(&mut g, P0, "Hill Giant", Zone::Battlefield);
    assert!(g.keywords(sky).contains(Keywords::FLYING));
    attack(&mut g, &[sky]);
    pass_pair(&mut g);
    let mut skip = g.clone();
    branch(&mut skip, Action::DeclineResolutionMana);
    settle(&mut skip);
    assert_eq!(stats(&skip, sky), (4, 3));
    branch(
        &mut g,
        Action::PayResolutionMana {
            payment: [0, 0, 0, 1, 0, 2],
        },
    );
    settle(&mut g);
    assert_eq!(stats(&g, sky), (5, 3));
    assert_eq!(stats(&g, ally), (4, 3));
    assert_eq!(stats(&g, enemy), (3, 3));
    g.finish_cleanup();
    assert_eq!(stats(&g, sky), (4, 3));
    assert!(!g.keywords(sky).contains(Keywords::FLYING));
}

#[test]
fn charge_triggers_for_every_knight_and_is_sacrificed_before_the_return() {
    let mut g = scenario(P0);
    let charge = put(&mut g, P0, "Knights' Charge", Zone::Battlefield);
    let team = ["Raging Redcap", "Three Tree Mascot", "Bear Cub"]
        .map(|name| put(&mut g, P0, name, Zone::Battlefield));
    attack(&mut g, &team);
    order(&mut g);
    assert_eq!(g.state.stack.len(), 2);
    settle(&mut g);
    assert_eq!(life(&g), [22, 18]);
    let revived =
        ["Raging Redcap", "Three Tree Mascot"].map(|name| put(&mut g, P0, name, Zone::Graveyard));
    let enemy = put(&mut g, P1, "Raging Redcap", Zone::Graveyard);
    let unrelated = put(&mut g, P0, "Bear Cub", Zone::Graveyard);
    branch(&mut g, activate(charge, 0));
    branch(
        &mut g,
        Action::PayCosts {
            payment: [1, 0, 1, 0, 0, 6],
        },
    );
    assert_eq!(g.object_view(charge).zone, Zone::Graveyard);
    assert!(revived.iter().all(|&id| !g.on_battlefield(id)));
    settle(&mut g);
    assert!(revived.iter().all(|&id| g.on_battlefield(id)));
    for id in [enemy, unrelated] {
        assert_eq!(g.object_view(id).zone, Zone::Graveyard);
    }
}

#[test]
fn korvold_sacrifices_another_permanent_on_entry_and_attack_and_still_draws_if_removed() {
    let mut g = scenario(P1);
    let [a, b] = [(); 2].map(|_| put(&mut g, P1, "Swamp", Zone::Battlefield));
    let dragon = put(&mut g, P1, "Korvold, Fae-Cursed King", Zone::Hand);
    cast(&mut g, dragon, None);
    pass_pair(&mut g);
    assert!(g.keywords(dragon).contains(Keywords::FLYING));
    pass_pair(&mut g);
    let object = g.object_ref(dragon);
    reject(&mut g, Action::Sacrifice { object });
    sacrifice(&mut g, a);
    settle(&mut g);
    assert_eq!(g.object_view(a).zone, Zone::Graveyard);
    assert_eq!(g.counter_count(dragon, CounterKind::PlusOne), 1);
    assert_eq!(g.state.players[1].cards_drawn_this_turn, 1);
    g.state.objects[dragon as usize].summoning_sick = false;
    attack(&mut g, &[dragon]);
    pass_pair(&mut g);
    sacrifice(&mut g, b);
    assert_eq!(g.object_view(b).zone, Zone::Graveyard);
    assert_eq!(g.state.stack.len(), 1);
    g.move_object(dragon, Zone::Exile);
    settle(&mut g);
    assert_eq!(g.state.players[1].cards_drawn_this_turn, 2);
}
