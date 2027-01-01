use crate::{forks::branch, support::*};
use Player::{P0 as P, P1 as Q};
use rustmage_core::{cards::*, engine::*};

fn passes(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}
fn expire(g: &mut Game) {
    g.state.step = Step::End;
    g.give_priority();
    passes(g);
}
fn play(g: &mut Game, name: &str, target: Option<CardId>) -> CardId {
    let id = put(g, P, name, Zone::Hand);
    cast(g, id, target.map(Target::Card));
    id
}
fn activate(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}
fn aim(id: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(id),
    }
}
fn cost(g: &Game, id: CardId) -> Action {
    Action::ChooseAdditionalCost {
        object: g.object_ref(id),
    }
}
fn finish(g: &mut Game) {
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(g, Action::FinishTargets);
    }
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(g);
    }
}
fn forbidden_costs(g: &mut Game, ids: &[CardId]) {
    for &id in ids {
        let action = cost(g, id);
        reject(g, action);
    }
}
fn choose_cost(g: &mut Game, id: CardId) {
    let action = cost(g, id);
    branch(g, action);
}

#[test]
fn oak_may_tap_a_new_creature_to_save_it_from_asphyxiate_but_cannot_reuse_a_mana_donor() {
    let mut g = scenario(P);
    let oak = put(&mut g, P, "Black Oak of Odunos", Zone::Battlefield);
    let enemy = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    reject(&mut g, activate(oak, 0));
    let donor = put(&mut g, P, "Deathcap Cultivator", Zone::Battlefield);
    g.state.players[0].mana = [0; 6];
    act(
        &mut g,
        Action::ActivateMana {
            card: donor,
            ability: 0,
            counter_payment: Counters::default(),
            payment: [0; 6],
            production: [0, 0, 1, 0, 0, 0],
        },
    );
    reject(&mut g, activate(oak, 0));
    g.state.players[0].mana = [8; 6];
    let new = play(&mut g, "Bear Cub", None);
    settle(&mut g);
    assert!(g.state.objects[new as usize].summoning_sick);
    let card = put(&mut g, P, "Asphyxiate", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card });
    reject(&mut g, aim(donor));
    act(&mut g, aim(new));
    pay(&mut g);
    let mut lethal = g.clone();
    settle(&mut lethal);
    assert_eq!(lethal.object_view(new).zone, Zone::Graveyard);
    act(&mut g, activate(oak, 0));
    forbidden_costs(&mut g, &[oak, donor, enemy]);
    choose_cost(&mut g, new);
    act(
        &mut g,
        Action::PayCosts {
            payment: [0, 0, 1, 0, 0, 0],
        },
    );
    assert!(g.object_view(new).tapped);
    assert_eq!(stats(&g, oak), (0, 5));
    settle(&mut g);
    assert!(g.on_battlefield(new));
    assert_eq!(stats(&g, oak), (1, 6));
    assert!(!g.object_view(oak).tapped);
    reject(&mut g, activate(oak, 0));
    let mut combat = g.clone();
    combat.state.step = Step::Attackers;
    combat.state.pending = Pending::Attackers;
    reject(&mut combat, Action::Attack { card: oak });
    expire(&mut g);
    assert_eq!(stats(&g, oak), (0, 5));
}

#[test]
fn champion_sacrifices_other_creatures_only_after_locking_x_graveyard_targets() {
    let mut g = scenario(P);
    let champion = put(&mut g, P, "Champion of Stray Souls", Zone::Battlefield);
    let a = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let b = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    let c = put(&mut g, P, "Hill Giant", Zone::Graveyard);
    let d = put(&mut g, P, "Serra Angel", Zone::Graveyard);
    let foe = put(&mut g, Q, "Elvish Visionary", Zone::Graveyard);
    let land = put(&mut g, P, "Swamp", Zone::Graveyard);
    g.state.players[0].mana = [0, 0, 2, 0, 0, 3];
    reject(&mut g, activate(champion, 1));
    act(&mut g, activate(champion, 0));
    reject(&mut g, Action::ChooseX { value: 3 });
    let mut zero = g.clone();
    act(&mut zero, Action::ChooseX { value: 0 });
    finish(&mut zero);
    settle(&mut zero);
    assert!(zero.object_view(champion).tapped);
    assert!(zero.on_battlefield(a) && zero.on_battlefield(b));
    assert_eq!(zero.state.players[0].mana, [0; 6]);
    branch(&mut g, Action::ChooseX { value: 2 });
    for id in [a, b, land, foe] {
        reject(&mut g, aim(id));
    }
    act(&mut g, aim(c));
    reject(&mut g, aim(c));
    reject(&mut g, Action::FinishTargets);
    act(&mut g, aim(d));
    finish(&mut g);
    if matches!(g.state.pending, Pending::CastCosts { .. }) {
        choose(&mut g, |a| matches!(a, Action::ChooseCastCost { .. }));
    }
    forbidden_costs(&mut g, &[champion]);
    choose_cost(&mut g, a);
    forbidden_costs(&mut g, &[a]);
    assert!(g.observe(Q).additional_cost.is_none());
    assert!(g.on_battlefield(a));
    choose_cost(&mut g, b);
    assert!(g.object_view(champion).tapped);
    assert_eq!(g.state.players[0].mana, [0; 6]);
    for id in [a, b, c, d] {
        assert_eq!(g.object_view(id).zone, Zone::Graveyard);
    }
    let mut partial = g.clone();
    partial.move_object(c, Zone::Exile);
    settle(&mut partial);
    assert!(partial.on_battlefield(d));
    assert_eq!(partial.object_view(c).zone, Zone::Exile);
    settle(&mut g);
    for id in [c, d] {
        assert!(g.on_battlefield(id));
        assert_eq!(g.object_view(id).controller, P);
    }
}

#[test]
fn champion_can_only_topdeck_its_exact_graveyard_incarnation() {
    let mut g = scenario(P);
    let champion = put(&mut g, P, "Champion of Stray Souls", Zone::Hand);
    reject(&mut g, activate(champion, 1));
    g.move_object(champion, Zone::Graveyard);
    reject(&mut g, activate(champion, 0));
    g.state.players[0].mana = [0, 0, 2, 0, 0, 5];
    act(&mut g, activate(champion, 1));
    pay(&mut g);
    assert_eq!(g.state.players[0].mana, [0; 6]);
    let mut gone = g.clone();
    gone.move_object(champion, Zone::Exile);
    gone.move_object(champion, Zone::Graveyard);
    settle(&mut gone);
    assert_eq!(gone.object_view(champion).zone, Zone::Graveyard);
    settle(&mut g);
    assert_eq!(g.top_library_card(P), Some(champion));
}

#[test]
fn eater_may_destroy_itself_or_target_its_own_sacrifice_but_must_pay_two_distinct_others() {
    let mut g = scenario(P);
    let eater = put(&mut g, P, "Eater of Hope", Zone::Battlefield);
    assert_eq!(stats(&g, eater), (6, 4));
    assert!(g.keywords(eater).contains(Keywords::FLYING));
    let enemy = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    reject(&mut g, activate(eater, 0));
    let a = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    reject(&mut g, activate(eater, 1));
    let b = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    g.state.players[0].mana = [0, 0, 1, 0, 0, 2];
    for target in [eater, a, enemy] {
        let mut h = g.clone();
        act(&mut h, activate(eater, 1));
        act(&mut h, aim(target));
        forbidden_costs(&mut h, &[eater, enemy]);
        choose_cost(&mut h, a);
        forbidden_costs(&mut h, &[a]);
        choose_cost(&mut h, b);
        reject(
            &mut h,
            Action::PayCosts {
                payment: [0, 0, 0, 0, 0, 2],
            },
        );
        assert!(h.on_battlefield(a) && h.on_battlefield(b));
        pay(&mut h);
        for id in [a, b] {
            assert_eq!(h.object_view(id).zone, Zone::Graveyard);
        }
        assert_eq!(h.state.players[0].mana, [0; 6]);
        settle(&mut h);
        assert_eq!(h.on_battlefield(eater), target != eater);
        assert_eq!(h.on_battlefield(enemy), target != enemy);
    }
}

#[test]
fn eater_sacrifices_borrowed_drifters_to_regenerate_once_and_mills_its_own_short_library() {
    for remaining in [2, 7] {
        let mut g = scenario(P);
        for _ in remaining..g.state.players[0].library.len() {
            let id = g.top_library_card(P).unwrap();
            g.move_object(id, Zone::Exile);
        }
        let eater = put(&mut g, P, "Eater of Hope", Zone::Battlefield);
        let drifters = put(&mut g, Q, "Forsaken Drifters", Zone::Battlefield);
        g.change_controller(g.object_ref(drifters), P);
        act(&mut g, activate(eater, 0));
        forbidden_costs(&mut g, &[eater]);
        choose_cost(&mut g, drifters);
        act(
            &mut g,
            Action::PayCosts {
                payment: [0, 0, 1, 0, 0, 0],
            },
        );
        assert_eq!(g.object_view(drifters).zone, Zone::Graveyard);
        assert_eq!(g.state.stack.len(), 2);
        settle(&mut g);
        assert_eq!(
            g.state.players[0].library.len(),
            remaining.saturating_sub(4)
        );
        assert_eq!(g.state.players[1].library.len(), 8);
        assert!(!g.object_view(eater).tapped);
        for expected in [Zone::Battlefield, Zone::Graveyard] {
            play(&mut g, "Murder", Some(eater));
            settle(&mut g);
            assert_eq!(g.object_view(eater).zone, expected);
            if expected == Zone::Battlefield {
                assert!(g.object_view(eater).tapped);
            }
        }
    }
}

#[test]
fn trawler_can_sacrifice_itself_in_response_to_its_own_return_trigger() {
    let mut g = scenario(P);
    let creature = put(&mut g, P, "Bear Cub", Zone::Graveyard);
    let enchantment = put(&mut g, P, "Knowledge and Power", Zone::Graveyard);
    let foreign = put(&mut g, Q, "Fate Unraveler", Zone::Graveyard);
    let first = put(&mut g, P, "Fate Unraveler", Zone::Graveyard);
    let second = put(&mut g, P, "Satyr Firedancer", Zone::Graveyard);
    let trawler = play(&mut g, "Odunos River Trawler", None);
    passes(&mut g);
    for id in [creature, enchantment, foreign] {
        reject(&mut g, aim(id));
    }
    branch(&mut g, aim(first));
    act(&mut g, activate(trawler, 0));
    for id in [creature, enchantment, foreign] {
        reject(&mut g, aim(id));
    }
    for id in [first, second] {
        let mut h = g.clone();
        act(&mut h, aim(id));
        reject(
            &mut h,
            Action::PayCosts {
                payment: [0, 0, 1, 0, 0, 0],
            },
        );
        act(
            &mut h,
            Action::PayCosts {
                payment: [1, 0, 0, 0, 0, 0],
            },
        );
        assert_eq!(h.object_view(trawler).zone, Zone::Graveyard);
        assert_eq!(h.state.stack.len(), 2);
        settle(&mut h);
        assert_eq!(h.object_view(first).zone, Zone::Hand);
        assert_eq!(
            h.object_view(second).zone,
            if id == second {
                Zone::Hand
            } else {
                Zone::Graveyard
            }
        );
    }
}

fn scry_two(g: &mut Game) {
    assert!(g.observe(Q).library_choice.is_none());
    assert_eq!(g.observe(P).library_choice.unwrap().remaining.len(), 2);
    for _ in 0..2 {
        choose(g, |a| {
            matches!(
                a,
                Action::ArrangeLibrary {
                    destination: LibraryDestination::Bottom,
                    ..
                }
            )
        });
    }
    settle(g);
}

#[test]
fn fated_return_grants_indestructible_only_to_the_actual_entrant_before_scrying() {
    let mut g = scenario(P);
    let id = put(&mut g, Q, "Hill Giant", Zone::Graveyard);
    play(&mut g, "Fated Return", Some(id));
    let mut invalid = g.clone();
    invalid.move_object(id, Zone::Exile);
    settle(&mut invalid);
    assert!(invalid.observe(P).library_choice.is_none());
    let mut prevented = g.clone();
    put(&mut prevented, Q, "Containment Priest", Zone::Battlefield);
    passes(&mut prevented);
    assert_eq!(prevented.object_view(id).zone, Zone::Exile);
    scry_two(&mut prevented);
    passes(&mut g);
    assert_eq!(g.object_view(id).controller, P);
    assert!(g.keywords(id).contains(Keywords::INDESTRUCTIBLE));
    scry_two(&mut g);
    play(&mut g, "Quasiduplicate", Some(id));
    settle(&mut g);
    let copy = g.controlled_token_ids(P).next().unwrap();
    assert!(!g.keywords(copy).contains(Keywords::INDESTRUCTIBLE));
    expire(&mut g);
    assert!(g.keywords(id).contains(Keywords::INDESTRUCTIBLE));
    g.move_object(id, Zone::Exile);
    g.move_object(id, Zone::Battlefield);
    assert!(!g.keywords(id).contains(Keywords::INDESTRUCTIBLE));
    let mut off = scenario(Q);
    let own = put(&mut off, P, "Bear Cub", Zone::Graveyard);
    act(&mut off, Action::Pass);
    play(&mut off, "Fated Return", Some(own));
    settle(&mut off);
    assert!(off.keywords(own).contains(Keywords::INDESTRUCTIBLE));
    assert!(off.observe(P).library_choice.is_none());
}

#[test]
fn gild_can_exile_a_token_and_its_tapped_gold_sacrifices_for_each_color() {
    let mut g = scenario(Q);
    let spell = put(&mut g, Q, "Dragon Fodder", Zone::Hand);
    cast(&mut g, spell, None);
    settle(&mut g);
    let token = g.controlled_token_ids(Q).next().unwrap();
    expire(&mut g);
    g.state.step = Step::Main1;
    g.state.players[0].mana = [0, 0, 1, 0, 0, 3];
    g.give_priority();
    play(&mut g, "Gild", Some(token));
    let mut gone = g.clone();
    gone.move_object(token, Zone::Exile);
    settle(&mut gone);
    assert_eq!(gone.controlled_token_ids(P).count(), 0);
    settle(&mut g);
    assert_eq!(g.controlled_token_ids(Q).count(), 1);
    let gold = g.controlled_token_ids(P).next().unwrap();
    assert!(g.has_subtype(gold, "Gold"));
    assert_eq!(g.object_view(gold).kinds, ARTIFACT_KIND);
    assert_eq!(g.object_view(gold).colors, 0);
    g.tap_objects_as(P, &[gold]);
    for color in 0..6 {
        let mut child = g.clone();
        let mut production = [0; 6];
        production[color] = 1;
        let action = Action::ActivateMana {
            card: gold,
            ability: 0,
            counter_payment: Counters::default(),
            payment: [0; 6],
            production,
        };
        if color == 5 {
            reject(&mut child, action);
        } else {
            branch(&mut child, action);
            assert_eq!(child.state.players[0].mana, production);
            assert_eq!(child.controlled_token_ids(P).count(), 0);
        }
    }
}
