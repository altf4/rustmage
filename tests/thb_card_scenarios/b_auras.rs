//! Enchant restrictions are distinct from entry targets and granted abilities.
use crate::support::*;
use crate::thb::{aim, branch, escape_action, pay_escape};
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

fn passes(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}

fn enchant(g: &mut Game, p: Player, name: &str, bearer: CardId) -> CardId {
    let aura = put(g, p, name, Zone::Hand);
    cast(g, aura, Some(Target::Card(bearer)));
    settle(g);
    aura
}

fn own_only(g: &mut Game, p: Player, name: &str, ours: CardId, theirs: CardId) -> CardId {
    let card = put(g, p, name, Zone::Hand);
    branch(g, Action::AnnounceCast { card });
    reject(
        g,
        Action::ChooseTarget {
            target: Target::Card(theirs),
        },
    );
    aim(g, Target::Card(ours));
    pay(g);
    passes(g);
    assert_eq!(g.object_view(card).attached_to, Some(g.object_ref(ours)));
    card
}

#[test]
fn lamprey_grants_lifelink_and_the_targeted_opponent_discards_up_to_their_whole_hand() {
    let p = Player::P1;
    for count in [1, 3] {
        let mut g = scenario(p);
        let ours = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
        let theirs = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
        let hand: Vec<_> = (0..count)
            .map(|_| put(&mut g, p.other(), "Forest", Zone::Hand))
            .collect();
        let aura = own_only(&mut g, p, "Aspect of Lamprey", ours, theirs);
        assert!(g.keywords(ours).contains(Keywords::LIFELINK));
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Player(p),
            },
        );
        aim(&mut g, Target::Player(p.other()));
        passes(&mut g);
        for &card in hand.iter().take(2) {
            assert_eq!(g.actor(), Some(p.other()));
            branch(&mut g, Action::Discard { card });
        }
        settle(&mut g);
        assert_eq!(g.hand_count(p.other()), hand.len().saturating_sub(2));
        for &id in hand.iter().take(2) {
            assert_eq!(g.object_view(id).zone, Zone::Graveyard);
        }
        g.change_controller(g.object_ref(ours), p.other());
        g.state_based_actions();
        assert_eq!(g.object_view(aura).zone, Zone::Graveyard);
        assert!(!g.keywords(ours).contains(Keywords::LIFELINK));
    }
}

#[test]
fn iroas_blessing_attaches_to_an_ally_then_damages_an_enemy_creature_or_planeswalker() {
    let p = Player::P0;
    let mut g = scenario(p);
    let ours = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let theirs = put(&mut g, p.other(), "Colossal Dreadmaw", Zone::Battlefield);
    let walker = put(&mut g, p.other(), "Liliana of the Veil", Zone::Battlefield);
    g.add_counter(walker, CounterKind::Loyalty, 5);
    own_only(&mut g, p, "Iroas's Blessing", ours, theirs);
    assert_eq!(stats(&g, ours), (3, 3));
    for target in [Target::Card(ours), Target::Player(p.other())] {
        reject(&mut g, Action::ChooseTarget { target });
    }
    for id in [theirs, walker] {
        let mut child = g.clone();
        aim(&mut child, Target::Card(id));
        settle(&mut child);
        assert_eq!(
            child.object_view(theirs).damage,
            if id == theirs { 4 } else { 0 }
        );
        assert_eq!(
            child.counter_count(walker, CounterKind::Loyalty),
            if id == walker { 1 } else { 5 }
        );
    }
}

#[test]
fn escaping_auras_pay_for_the_exact_target_and_leave_with_the_bearer() {
    let p = Player::P0;
    for (name, cost, body, haste) in [
        ("Mogis's Favor", [0, 0, 1, 0, 0, 2], (4, 1), false),
        ("Escape Velocity", [0, 0, 0, 1, 0, 1], (3, 2), true),
    ] {
        let mut g = scenario(p);
        let aura = put(&mut g, p, name, Zone::Graveyard);
        let bearer = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
        let land = put(&mut g, p.other(), "Swamp", Zone::Battlefield);
        let fuel = [(); 2].map(|_| put(&mut g, p, "Island", Zone::Graveyard));
        g.state.players[p.index()].mana = cost;
        let action = escape_action(&g, aura, None);
        branch(&mut g, action);
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(land),
            },
        );
        aim(&mut g, Target::Card(bearer));
        pay_escape(&mut g, &fuel);
        settle(&mut g);
        assert_eq!(g.state.players[p.index()].mana, [0; 6]);
        assert!(g.object_view(aura).escaped);
        assert_eq!(g.object_view(aura).attached_to, Some(g.object_ref(bearer)));
        assert_eq!(stats(&g, bearer), body);
        assert_eq!(g.keywords(bearer).contains(Keywords::HASTE), haste);
        g.move_object(bearer, Zone::Hand);
        g.state_based_actions();
        assert_eq!(g.object_view(aura).zone, Zone::Graveyard);
        assert!(!g.object_view(aura).escaped);
    }
}

#[test]
fn mire_and_eidolon_use_all_and_only_the_controllers_auras_as_the_creature_dies() {
    let p = Player::P1;
    let mut g = scenario(p);
    let observer = put(&mut g, p, "Hateful Eidolon", Zone::Battlefield);
    assert!(g.keywords(observer).contains(Keywords::LIFELINK));
    let bearer = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let other = put(&mut g, p.other(), "Colossal Dreadmaw", Zone::Battlefield);
    enchant(&mut g, p, "Mire's Grasp", other);
    assert_eq!(stats(&g, other), (3, 3));
    let foreign = enchant(&mut g, p, "Escape Velocity", bearer);
    g.change_controller(g.object_ref(foreign), p.other());
    let mut none = g.clone();
    let kill = put(&mut none, p, "Murder", Zone::Hand);
    cast(&mut none, kill, Some(Target::Card(bearer)));
    passes(&mut none);
    assert_eq!(none.state.stack.len(), 1);
    settle(&mut none);
    assert_eq!(none.hand_count(p), 0);
    let favor = enchant(&mut g, p, "Mogis's Favor", bearer);
    let grasp = enchant(&mut g, p, "Mire's Grasp", bearer);
    for id in [bearer, foreign, favor, grasp] {
        assert_eq!(g.object_view(id).zone, Zone::Graveyard);
    }
    assert_eq!(g.hand_count(p), 2);
}

#[test]
fn inevitable_end_is_the_bearers_ability_and_can_cost_the_bearer_itself() {
    let p = Player::P0;
    let mut g = scenario(p);
    let ours = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let bearer = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let other = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    let aura = enchant(&mut g, p, "Inevitable End", bearer);
    g.begin_step(Step::Upkeep);
    g.prepare_triggers();
    assert!(g.state.stack.is_empty());
    g.state.active = p.other();
    g.state.priority = p.other();
    g.begin_step(Step::Upkeep);
    g.prepare_triggers();
    let item = g.state.stack.last().unwrap();
    assert_eq!(item.controller, p.other());
    assert_eq!(item.source.unwrap().id, bearer);
    passes(&mut g);
    let object = g.object_ref(ours);
    reject(&mut g, Action::Sacrifice { object });
    for id in [other, bearer] {
        let mut child = g.clone();
        branch(
            &mut child,
            Action::Sacrifice {
                object: g.object_ref(id),
            },
        );
        settle(&mut child);
        assert_eq!(child.object_view(id).zone, Zone::Graveyard);
        assert_eq!(
            child.object_view(aura).zone,
            if id == bearer {
                Zone::Graveyard
            } else {
                Zone::Battlefield
            }
        );
    }
}

#[test]
fn minions_return_responds_to_removal_and_tracks_only_that_graveyard_object() {
    let p = Player::P1;
    let mut g = scenario(p.other());
    let target = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    let murder = put(&mut g, p.other(), "Murder", Zone::Hand);
    let aura = put(&mut g, p, "Minion's Return", Zone::Hand);
    cast(&mut g, murder, Some(Target::Card(target)));
    act(&mut g, Action::Pass);
    cast(&mut g, aura, Some(Target::Card(target)));
    passes(&mut g);
    assert_eq!(g.object_view(aura).attached_to, Some(g.object_ref(target)));
    passes(&mut g);
    assert_eq!(g.object_view(target).zone, Zone::Graveyard);
    assert_eq!(g.object_view(aura).zone, Zone::Graveyard);
    let mut stale = g.clone();
    stale.move_object(target, Zone::Exile);
    stale.move_object(target, Zone::Graveyard);
    settle(&mut stale);
    assert_eq!(stale.object_view(target).zone, Zone::Graveyard);
    settle(&mut g);
    let returned = g.object_view(target);
    assert_eq!(returned.zone, Zone::Battlefield);
    assert_eq!((returned.owner, returned.controller), (p.other(), p));
}

#[test]
fn aspect_of_manticore_flashes_in_and_keeps_only_its_power_bonus_after_cleanup() {
    let p = Player::P0;
    let mut g = scenario(p);
    g.state.active = p.other();
    let bearer = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    enchant(&mut g, p, "Aspect of Manticore", bearer);
    assert_eq!(stats(&g, bearer), (4, 2));
    assert!(g.keywords(bearer).contains(Keywords::FIRST_STRIKE));
    g.state.step = Step::End;
    passes(&mut g);
    assert_eq!(stats(&g, bearer), (4, 2));
    assert!(!g.keywords(bearer).contains(Keywords::FIRST_STRIKE));
}

#[test]
fn impending_doom_requires_an_attack_and_damages_the_last_controller() {
    let p = Player::P1;
    let mut g = scenario(p);
    let card = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let aura = enchant(&mut g, p, "Impending Doom", card);
    assert_eq!(stats(&g, card), (5, 5));
    let mut combat = g.clone();
    combat.begin_step(Step::BeginCombat);
    passes(&mut combat);
    reject(&mut combat, Action::FinishAttackers);
    branch(&mut combat, Action::Attack { card });
    g.change_controller(g.object_ref(card), p.other());
    let kill = put(&mut g, p, "Murder", Zone::Hand);
    cast(&mut g, kill, Some(Target::Card(card)));
    passes(&mut g);
    assert_eq!(g.state.stack.last().unwrap().source.unwrap().id, aura);
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].life, 20);
    assert_eq!(g.state.players[p.other().index()].life, 17);
    assert_eq!(
        g.state.players[p.other().index()].damage_received_this_turn,
        3
    );
}

#[test]
fn temple_thief_slips_past_both_enchanted_and_enchantment_creatures() {
    let p = Player::P1;
    let mut g = scenario(p);
    let attacker = put(&mut g, p, "Temple Thief", Zone::Battlefield);
    let ordinary = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    let enchanted = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    let enchantment = put(&mut g, p.other(), "Nyxborn Brute", Zone::Battlefield);
    enchant(&mut g, p, "Mogis's Favor", enchanted);
    g.begin_step(Step::BeginCombat);
    passes(&mut g);
    act(&mut g, Action::Attack { card: attacker });
    act(&mut g, Action::FinishAttackers);
    passes(&mut g);
    for blocker in [enchanted, enchantment] {
        reject(&mut g, Action::Block { blocker, attacker });
    }
    branch(
        &mut g,
        Action::Block {
            blocker: ordinary,
            attacker,
        },
    );
}
