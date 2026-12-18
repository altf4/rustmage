//! Shared card identities in the THB pool. Check the played cards, not only their catalogue rows.
use crate::support::*;
use crate::thb::{aim, branch, pay_card};
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const D: Player = Player::P1;
fn resolve(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}
fn target(card: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(card),
    }
}

fn destroy_enchantment(g: &mut Game, card: CardId) {
    let spell = put(g, P, "Return to Nature", Zone::Hand);
    act(g, Action::AnnounceCast { card: spell });
    branch(g, Action::ChooseMode { mode: 1 });
    aim(g, Target::Card(card));
    pay(g);
    settle(g);
    assert_eq!(g.object_view(card).zone, Zone::Graveyard);
}

#[test]
fn banishing_light_exiles_an_opposing_planeswalker_only_while_the_source_remains() {
    let mut g = scenario(D);
    let walker = put(&mut g, D, "Karn, Living Legacy", Zone::Hand);
    cast(&mut g, walker, None);
    settle(&mut g);
    assert_eq!(g.counter_count(walker, CounterKind::Loyalty), 4);
    g.add_counter(walker, CounterKind::Loyalty, 1);
    let old = g.object_ref(walker);
    let land = put(&mut g, D, "Temple of Malice", Zone::Battlefield);
    let own = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    g.state.active = P;
    g.state.priority = P;
    let light = put(&mut g, P, "Banishing Light", Zone::Hand);
    cast(&mut g, light, None);
    resolve(&mut g);
    reject(&mut g, Action::FinishTargets);
    for id in [own, land, light] {
        reject(&mut g, target(id));
    }
    aim(&mut g, Target::Card(walker));
    let mut early = g.clone();
    destroy_enchantment(&mut early, light);
    assert_eq!(early.object_ref(walker), old);
    assert_eq!(early.counter_count(walker, CounterKind::Loyalty), 5);
    settle(&mut g);
    assert_eq!(g.object_view(walker).zone, Zone::Exile);
    destroy_enchantment(&mut g, light);
    assert_ne!(g.object_ref(walker), old);
    assert_eq!(g.object_view(walker).zone, Zone::Battlefield);
    assert_eq!(g.object_view(walker).controller, D);
    assert_eq!(g.counter_count(walker, CounterKind::Loyalty), 4);
}

#[test]
fn return_to_nature_chooses_one_of_three_distinct_target_sets() {
    let mut g = scenario(P);
    let artifact = put(&mut g, P, "Bronze Sword", Zone::Battlefield);
    let enchantment = put(&mut g, D, "Furious Rise", Zone::Battlefield);
    let land = put(&mut g, D, "Forest", Zone::Graveyard);
    let spell = put(&mut g, P, "Return to Nature", Zone::Hand);
    branch(&mut g, Action::AnnounceCast { card: spell });
    for (mode, wanted, zone) in [
        (0, artifact, Zone::Graveyard),
        (1, enchantment, Zone::Graveyard),
        (2, land, Zone::Exile),
    ] {
        let mut child = g.clone();
        branch(&mut child, Action::ChooseMode { mode });
        for id in [artifact, enchantment, land] {
            if id != wanted {
                reject(&mut child, target(id));
            }
        }
        aim(&mut child, Target::Card(wanted));
        pay(&mut child);
        settle(&mut child);
        assert_eq!(child.object_view(wanted).zone, zone);
    }
}

#[test]
fn plummet_rechecks_flying_after_the_source_of_flying_leaves() {
    let mut g = scenario(P);
    let body = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let wings = put(&mut g, P, "Wings of Hubris", Zone::Battlefield);
    let spell = put(&mut g, P, "Plummet", Zone::Hand);
    reject(&mut g, Action::AnnounceCast { card: spell });
    act(
        &mut g,
        Action::AnnounceActivate {
            card: wings,
            ability: 1,
            counter_payment: Counters::default(),
        },
    );
    aim(&mut g, Target::Card(body));
    pay(&mut g);
    settle(&mut g);
    cast(&mut g, spell, Some(Target::Card(body)));
    let mut grounded = g.clone();
    branch(
        &mut grounded,
        Action::Activate {
            card: wings,
            ability: 0,
            payment: [0; 6],
            target: None,
            counter_payment: Counters::default(),
        },
    );
    settle(&mut grounded);
    assert_eq!(grounded.object_view(body).zone, Zone::Battlefield);
    settle(&mut g);
    assert_eq!(g.object_view(body).zone, Zone::Graveyard);
}

#[test]
fn thrill_needs_another_card_discards_before_resolution_and_draws_two() {
    let mut g = scenario(P);
    let spell = put(&mut g, P, "Thrill of Possibility", Zone::Hand);
    let announce = Action::AnnounceCast { card: spell };
    reject(&mut g, announce.clone());
    let fuel = put(&mut g, P, "Forest", Zone::Hand);
    let foreign = put(&mut g, D, "Mountain", Zone::Hand);
    let drawn = ["Plains", "Island"].map(|name| put(&mut g, P, name, Zone::Library));
    branch(&mut g, announce);
    assert!(g.observe(D).additional_cost.is_none());
    for id in [foreign, spell] {
        let object = g.object_ref(id);
        reject(&mut g, Action::ChooseAdditionalCost { object });
    }
    pay_card(&mut g, fuel);
    pay(&mut g);
    assert_eq!(g.object_view(fuel).zone, Zone::Graveyard);
    assert_eq!(g.hand_count(P), 0);
    let mut stopped = g.clone();
    let stack = stopped.state.stack.last().unwrap().id;
    assert!(stopped.counter_stack_item(stack, false));
    assert_eq!(stopped.hand_count(P), 0);
    assert_eq!(stopped.object_view(fuel).zone, Zone::Graveyard);
    settle(&mut g);
    assert_eq!(g.hand_count(P), 2);
    for id in drawn {
        assert_eq!(g.object_view(id).zone, Zone::Hand);
    }
}

#[test]
fn lantern_has_a_mandatory_entry_target_and_two_distinct_tap_sacrifice_abilities() {
    let mut g = scenario(P);
    let own = put(&mut g, P, "Forest", Zone::Graveyard);
    let first = put(&mut g, D, "Bear Cub", Zone::Graveyard);
    let second = put(&mut g, D, "Shock", Zone::Graveyard);
    let lantern = put(&mut g, P, "Soul-Guide Lantern", Zone::Hand);
    cast(&mut g, lantern, None);
    resolve(&mut g);
    reject(&mut g, Action::FinishTargets);
    reject(&mut g, target(lantern));
    assert!(g.legal_actions().contains(&target(own)));
    aim(&mut g, Target::Card(first));
    settle(&mut g);
    assert_eq!(g.object_view(first).zone, Zone::Exile);
    for ability in [0, 1] {
        let mut child = g.clone();
        let payment = [0, 0, 0, 0, 0, u32::from(ability)];
        child.state.players[P.index()].mana = payment;
        let activate = Action::Activate {
            card: lantern,
            ability,
            payment,
            target: None,
            counter_payment: Counters::default(),
        };
        let mut tapped = child.clone();
        tapped.tap_objects_as(P, &[lantern]);
        reject(&mut tapped, activate.clone());
        branch(&mut child, activate);
        assert_eq!(child.object_view(lantern).zone, Zone::Graveyard);
        assert_eq!(child.state.players[P.index()].mana, [0; 6]);
        let late = put(&mut child, D, "Island", Zone::Graveyard);
        settle(&mut child);
        for card in [own, lantern] {
            assert_eq!(child.object_view(card).zone, Zone::Graveyard);
        }
        for card in [second, late] {
            assert_eq!(
                child.object_view(card).zone,
                if ability == 0 {
                    Zone::Exile
                } else {
                    Zone::Graveyard
                }
            );
        }
        assert_eq!(child.hand_count(P), usize::from(ability));
    }
}
