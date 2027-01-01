//! Monstrosity remembers the first resolving value independently of counters.
use crate::{jou_green_cards::*, support::*};
use rustmage_core::{cards::*, engine::*};

fn tokens(g: &Game) -> Vec<CardId> {
    g.state
        .objects
        .iter()
        .enumerate()
        .filter(|(_, o)| o.zone == Zone::Battlefield && o.is_token())
        .map(|(i, _)| i as CardId)
        .collect()
}

#[test]
fn fixed_monstrosity_applies_once_and_the_cockatrice_can_enter_on_the_other_turn() {
    for (name, cost, base, final_stats) in [
        ("Ravenous Leucrocota", [0, 0, 0, 0, 1, 6], (2, 4), (5, 7)),
        (
            "Fleetfeather Cockatrice",
            [0, 1, 0, 0, 1, 5],
            (3, 3),
            (6, 6),
        ),
    ] {
        let mut g = scenario(P);
        let flying = name == "Fleetfeather Cockatrice";
        let owner = if flying { Q } else { P };
        let source = put(&mut g, owner, name, Zone::Hand);
        if flying {
            act(&mut g, Action::Pass);
        }
        cast(&mut g, source, None);
        settle(&mut g);
        assert_eq!(stats(&g, source), base);
        if flying {
            assert!(
                g.keywords(source).contains(
                    Keywords::FLASH
                        .union(Keywords::FLYING)
                        .union(Keywords::DEATHTOUCH)
                )
            );
            act(&mut g, Action::Pass);
        } else {
            let mut combat = g.clone();
            end_turn(&mut combat);
            end_turn(&mut combat);
            combat.state.step = Step::Attackers;
            combat.state.pending = Pending::Attackers;
            act(&mut combat, Action::Attack { card: source });
            act(&mut combat, Action::FinishAttackers);
            assert!(!combat.object_view(source).tapped);
        }
        g.state.players[owner.index()].mana = cost;
        let mut wrong = g.clone();
        let mana = &mut wrong.state.players[owner.index()].mana;
        mana[if flying { 1 } else { 4 }] -= 1;
        mana[5] += 1;
        reject(&mut wrong, activation(source, 0));
        for _ in 0..2 {
            g.state.players[owner.index()].mana = cost;
            activate(&mut g, source, 0, &[]);
            assert_eq!(g.state.players[owner.index()].mana, [0; 6]);
        }
        settle(&mut g);
        assert!(g.object_view(source).monstrous);
        assert_eq!(g.counter_count(source, CounterKind::PlusOne), 3);
        assert_eq!(stats(&g, source), final_stats);
    }
}

#[test]
fn broodmaster_pays_twice_x_and_the_trigger_keeps_x_after_source_removal() {
    for (x, season, expected) in [(0, false, 0), (2, false, 2), (2, true, 4)] {
        let mut g = scenario(Q);
        let hydra = put(&mut g, Q, "Hydra Broodmaster", Zone::Battlefield);
        if season {
            put(&mut g, Q, "Doubling Season", Zone::Battlefield);
        }
        g.state.players[1].mana = [0, 0, 0, 0, 1, 2 * x];
        act(&mut g, activation(hydra, 0));
        reject(&mut g, Action::ChooseX { value: x + 1 });
        fork(&mut g, Action::ChooseX { value: x });
        pay(&mut g);
        assert_eq!(g.state.players[1].mana, [0; 6]);
        let mut gone = g.clone();
        gone.move_object(hydra, Zone::Graveyard);
        settle(&mut gone);
        assert!(tokens(&gone).is_empty());
        passes(&mut g);
        assert!(g.object_view(hydra).monstrous);
        assert_eq!(g.counter_count(hydra, CounterKind::PlusOne), expected);
        assert!(tokens(&g).is_empty());
        assert_eq!(g.state.stack.last().unwrap().x, Some(x));
        g.move_object(hydra, Zone::Graveyard);
        settle(&mut g);
        let made = tokens(&g);
        assert_eq!(made.len(), expected as usize);
        for id in made {
            let v = g.object_view(id);
            assert_eq!((v.controller, v.colors, v.kinds), (Q, 16, CREATURE_KIND));
            assert!(v.has_subtype("Hydra"));
            assert_eq!((v.power, v.toughness), (2, 2));
            assert_eq!(g.counter_count(id, CounterKind::PlusOne), 0);
        }
    }
}

#[test]
fn giant_reach_follows_monstrous_status_and_combat_damage_sacrifices_it_once() {
    let mut g = scenario(P);
    let giant = put(&mut g, Q, "Swarmborn Giant", Zone::Battlefield);
    assert!(!g.keywords(giant).contains(Keywords::REACH));
    let burn = put(&mut g, P, "Shock", Zone::Hand);
    cast(&mut g, burn, Some(Target::Player(Q)));
    settle(&mut g);
    assert_eq!(g.object_view(giant).zone, Zone::Battlefield);
    act(&mut g, Action::Pass);
    g.state.players[1].mana = [0, 0, 0, 0, 2, 4];
    activate(&mut g, giant, 0, &[]);
    settle(&mut g);
    assert_eq!(stats(&g, giant), (8, 8));
    assert_eq!(g.state.players[1].mana, [0; 6]);
    g.pay_counters(giant, &Counters::of(CounterKind::PlusOne, 2));
    assert!(g.keywords(giant).contains(Keywords::REACH));
    let a = put(&mut g, P, "Wind Drake", Zone::Battlefield);
    let b = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    attack(&mut g, &[a, b]);
    assert!(g.legal_actions().contains(&Action::Block {
        blocker: giant,
        attacker: a
    }));
    act(&mut g, Action::FinishBlockers);
    passes(&mut g);
    assert_eq!(g.state.players[1].life, 14);
    assert_eq!(g.state.stack.len(), 1);
    let mut stolen = g.clone();
    stolen.change_controller(stolen.object_ref(giant), P);
    settle(&mut stolen);
    assert_eq!(stolen.object_view(giant).zone, Zone::Battlefield);
    settle(&mut g);
    assert_eq!(g.object_view(giant).zone, Zone::Graveyard);
    assert!(!g.object_view(giant).monstrous);
}

#[test]
fn revel_creates_four_hasty_satyrs_that_can_immediately_attack() {
    let mut g = scenario(P);
    put(&mut g, P, "Underworld Coinsmith", Zone::Battlefield);
    let spell = put(&mut g, P, "Revel of the Fallen God", Zone::Hand);
    cast(&mut g, spell, None);
    settle(&mut g);
    let satyrs = tokens(&g);
    assert_eq!(satyrs.len(), 4);
    assert_eq!(g.state.players[0].life, 20);
    for &id in &satyrs {
        let v = g.object_view(id);
        assert_eq!((v.controller, v.colors, v.kinds), (P, 24, CREATURE_KIND));
        assert!(v.has_subtype("Satyr"));
        assert!(v.keywords.contains(Keywords::HASTE));
        assert_eq!((v.power, v.toughness), (2, 2));
    }
    let mut later = g.clone();
    end_turn(&mut later);
    assert!(later.keywords(satyrs[0]).contains(Keywords::HASTE));
    attack(&mut g, &satyrs);
    act(&mut g, Action::FinishBlockers);
    passes(&mut g);
    assert_eq!(g.state.players[1].life, 12);
}
