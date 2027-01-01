//! The creature card and its Aura spell share one permanent incarnation.
use crate::{
    forks::{aim, branch},
    support::*,
};
use ChoiceColor::{Black, Blue, Red, White};
use Player::{P0 as P, P1 as Q};
use rustmage_core::{cards::*, engine::*};

fn bestow(name: &str, cost: ManaCost, value: u64, size: (i128, i128)) -> (Game, CardId, CardId) {
    let mut g = scenario(P);
    let id = put(&mut g, P, name, Zone::Hand);
    let announce = Action::AnnouncePrintedManaAlternative {
        object: g.object_ref(id),
        face: CastFace::Bestow,
        cost,
        flash_surcharge: false,
        origin: PaidCastOrigin::Ordinary,
    };
    reject(&mut g, announce.clone());
    let mut body = g.clone();
    cast(&mut body, id, None);
    assert_eq!(body.state.stack.last().unwrap().mana_value(), value);
    assert_eq!(body.object_view(id).kinds, CREATURE_KIND | ENCHANTMENT_KIND);
    settle(&mut body);
    assert_eq!(stats(&body, id), size);
    let host = put(&mut g, Q, "Grizzly Bears", Zone::Battlefield);
    let mut exact = cost.colored;
    exact[5] += cost.generic;
    g.state.players[0].mana = exact;
    g.state.players[0].mana[5] -= 1;
    reject(&mut g, announce.clone());
    g.state.players[0].mana = exact;
    branch(&mut g, announce);
    aim(&mut g, Target::Card(host));
    pay(&mut g);
    assert_eq!(g.state.players[0].mana, [0; 6]);
    assert_eq!(g.state.stack.last().unwrap().mana_value(), value);
    assert_eq!(g.object_view(id).kinds, ENCHANTMENT_KIND);
    assert!(g.object_view(id).has_subtype("Aura"));
    let mut missing = g.clone();
    missing.move_object(host, Zone::Hand);
    settle(&mut missing);
    assert_eq!(stats(&missing, id), size);
    assert!(missing.is_creature(id));
    assert_eq!(missing.object_view(id).attached_to, None);
    settle(&mut g);
    assert!(!g.is_creature(id));
    assert_eq!(g.object_view(id).attached_to, Some(g.object_ref(host)));
    assert_eq!(g.object_view(id).controller, P);
    assert_eq!(stats(&g, host), (size.0 + 2, size.1 + 2));
    (g, id, host)
}
fn detach(g: &mut Game, id: CardId, host: CardId) {
    let previous = g.object_ref(id);
    g.move_object(host, Zone::Hand);
    g.state_based_actions();
    assert_eq!(g.object_ref(id), previous);
    assert!(g.is_creature(id));
    assert_eq!(g.object_view(id).attached_to, None);
    assert!(!g.has_subtype(id, "Aura"));
}

#[test]
fn nyxborn_cards_pay_their_distinct_bestow_costs_and_keep_their_bodies_when_detached() {
    for (name, cost, value, size) in [
        (
            "Nyxborn Shieldmate",
            ManaCost::with_symbols(2, &[White]),
            1,
            (1, 2),
        ),
        (
            "Nyxborn Triton",
            ManaCost::with_symbols(4, &[Blue]),
            3,
            (2, 3),
        ),
        (
            "Nyxborn Eidolon",
            ManaCost::with_symbols(4, &[Black]),
            2,
            (2, 1),
        ),
        (
            "Nyxborn Rollicker",
            ManaCost::with_symbols(1, &[Red]),
            1,
            (1, 1),
        ),
    ] {
        let (mut g, id, host) = bestow(name, cost, value, size);
        detach(&mut g, id, host);
        assert_eq!(stats(&g, id), size);
    }
}

#[test]
fn herald_confers_flying_and_charges_only_its_controller_on_upkeep_in_either_form() {
    let (mut g, id, host) = bestow(
        "Herald of Torment",
        ManaCost::with_symbols(3, &[Black; 2]),
        3,
        (3, 3),
    );
    assert!(g.keywords(host).contains(Keywords::FLYING));
    for attached in [true, false] {
        if !attached {
            detach(&mut g, id, host);
            assert!(g.keywords(id).contains(Keywords::FLYING));
        }
        for active in [P, Q] {
            let mut trial = g.clone();
            trial.state.active = active;
            trial.begin_step(Step::Upkeep);
            trial.prepare_triggers();
            assert_eq!(trial.state.stack.len(), usize::from(active == P));
            settle(&mut trial);
            assert_eq!(
                trial.state.players[0].life,
                if active == P { 19 } else { 20 }
            );
            assert_eq!(trial.state.players[1].life, 20);
        }
    }
}

fn attack(g: &mut Game, player: Player, action: Action) {
    g.state.active = player;
    g.state.priority = player;
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    act(g, action);
    act(g, Action::FinishAttackers);
    assert_eq!(g.state.stack.len(), 1);
}

#[test]
fn spiteful_returned_drains_the_defending_player_even_when_its_bearer_attacks_a_planeswalker() {
    let (mut g, id, host) = bestow(
        "Spiteful Returned",
        ManaCost::with_symbols(3, &[Black]),
        2,
        (1, 1),
    );
    let walker = put(&mut g, P, "Liliana of the Veil", Zone::Battlefield);
    g.add_counter(walker, CounterKind::Loyalty, 3);
    let defender = g.object_ref(walker);
    attack(
        &mut g,
        Q,
        Action::AttackPlaneswalker {
            card: host,
            defender,
        },
    );
    detach(&mut g, id, host);
    settle(&mut g);
    assert_eq!((g.state.players[0].life, g.state.players[1].life), (18, 20));
    let mut g = scenario(P);
    let id = put(&mut g, P, "Spiteful Returned", Zone::Battlefield);
    attack(&mut g, P, Action::Attack { card: id });
    settle(&mut g);
    assert_eq!((g.state.players[0].life, g.state.players[1].life), (20, 18));
}

fn pump(g: &mut Game, id: CardId) {
    g.state.players[0].mana = ManaCost::RED.colored;
    act(
        g,
        Action::AnnounceActivate {
            card: id,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    pay(g);
    assert_eq!(g.state.players[0].mana, [0; 6]);
}

#[test]
fn everflame_decides_what_to_pump_on_resolution_and_never_moves_the_bonus_afterward() {
    let (mut g, id, host) = bestow(
        "Everflame Eidolon",
        ManaCost::with_symbols(2, &[Red]),
        2,
        (1, 1),
    );
    pump(&mut g, id);
    let mut early = g.clone();
    detach(&mut early, id, host);
    settle(&mut early);
    assert_eq!(stats(&early, id), (2, 1));
    pump(&mut early, id);
    settle(&mut early);
    assert_eq!(stats(&early, id), (3, 1));
    early.begin_step(Step::Cleanup);
    early.finish_cleanup();
    assert_eq!(stats(&early, id), (1, 1));
    let mut removed = g.clone();
    removed.move_object(id, Zone::Exile);
    settle(&mut removed);
    assert_eq!(stats(&removed, host), (3, 2));
    settle(&mut g);
    assert_eq!(stats(&g, host), (4, 3));
    detach(&mut g, id, host);
    assert_eq!(stats(&g, id), (1, 1));
}

#[test]
fn everflame_follows_its_last_enchanted_god_through_devotion_loss() {
    let mut g = scenario(P);
    let god = put(&mut g, P, "Mogis, God of Slaughter", Zone::Battlefield);
    let black = put(&mut g, P, "Phyrexian Obliterator", Zone::Battlefield);
    put(&mut g, P, "Hill Giant", Zone::Battlefield);
    let gear = put(&mut g, P, "Adventuring Gear", Zone::Battlefield);
    assert!(g.attach_equipment(g.object_ref(gear), g.object_ref(god)));
    let eidolon = put(&mut g, P, "Everflame Eidolon", Zone::Hand);
    let object = g.object_ref(eidolon);
    branch(
        &mut g,
        Action::AnnouncePrintedManaAlternative {
            object,
            face: CastFace::Bestow,
            cost: ManaCost::with_symbols(2, &[Red]),
            flash_surcharge: false,
            origin: PaidCastOrigin::Ordinary,
        },
    );
    aim(&mut g, Target::Card(god));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(stats(&g, god), (8, 6));

    let land = put(&mut g, P, "Forest", Zone::Hand);
    act(&mut g, Action::PlayLand { card: land });
    pump(&mut g, eidolon);
    assert_eq!(g.state.stack.len(), 2);
    for card in [eidolon, gear, black] {
        g.move_object(card, Zone::Exile);
    }
    assert!(!g.is_creature(god));
    let mut blinked = g.clone();
    blinked.move_object(god, Zone::Exile);
    blinked.move_object(god, Zone::Battlefield);
    settle(&mut blinked);
    blinked.move_object(black, Zone::Battlefield);
    assert_eq!(stats(&blinked, god), (7, 5));

    settle(&mut g);
    // CR 303.4m and 208.3a follow the enchanted object through the type
    // change. Gear's landfall requires an equipped creature (CR 301.5f).
    g.move_object(black, Zone::Battlefield);
    assert_eq!(stats(&g, god), (8, 5));
    g.begin_step(Step::Cleanup);
    g.finish_cleanup();
    assert_eq!(stats(&g, god), (7, 5));
}

#[test]
fn thunderous_might_counts_its_controllers_current_red_devotion_for_the_triggering_bearer() {
    let mut g = scenario(P);
    let host = put(&mut g, Q, "Grizzly Bears", Zone::Battlefield);
    let other = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    let aura = put(&mut g, P, "Thunderous Might", Zone::Hand);
    cast(&mut g, aura, Some(Target::Card(host)));
    settle(&mut g);
    attack(&mut g, Q, Action::Attack { card: host });
    put(&mut g, P, "Goblin Chainwhirler", Zone::Battlefield);
    let mut gone = g.clone();
    gone.move_object(aura, Zone::Hand);
    settle(&mut gone);
    assert_eq!(stats(&gone, host), (5, 2));
    g.state.objects[aura as usize].attached_to = Some(g.object_ref(other));
    settle(&mut g);
    assert_eq!(stats(&g, host), (6, 2));
    assert_eq!(stats(&g, other), (3, 3));
    g.begin_step(Step::Cleanup);
    g.finish_cleanup();
    assert_eq!(stats(&g, host), (2, 2));
}

#[test]
fn thunderous_might_follows_the_attacking_god_even_if_devotion_drops_before_resolution() {
    let mut g = scenario(P);
    let god = put(&mut g, P, "Mogis, God of Slaughter", Zone::Battlefield);
    let attacker = g.object_ref(god);
    let black = put(&mut g, P, "Phyrexian Obliterator", Zone::Battlefield);
    put(&mut g, P, "Boggart Brute", Zone::Battlefield);
    let aura = put(&mut g, P, "Thunderous Might", Zone::Hand);
    cast(&mut g, aura, Some(Target::Card(god)));
    settle(&mut g);
    assert_eq!(stats(&g, god), (7, 5));
    attack(&mut g, P, Action::Attack { card: god });
    let mut blinked = g.clone();
    blinked.move_object(god, Zone::Exile);
    blinked.move_object(god, Zone::Battlefield);
    settle(&mut blinked);
    assert_eq!(stats(&blinked, god), (7, 5));

    g.move_object(black, Zone::Graveyard);
    g.state_based_actions();
    assert!(!g.is_creature(god));
    assert_eq!(g.object_view(aura).zone, Zone::Graveyard);
    settle(&mut g);
    // Only Mogis and the Brute contributed red symbols when the trigger resolved.
    put(&mut g, P, "Phyrexian Obliterator", Zone::Battlefield);
    assert_eq!(g.object_ref(god), attacker);
    assert_eq!(stats(&g, god), (9, 5));
    g.begin_step(Step::Cleanup);
    g.finish_cleanup();
    assert_eq!(stats(&g, god), (7, 5));
}
