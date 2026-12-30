//! Equip timing and costs, blocking triggers and exact attachment history.
use crate::support::*;
use crate::thb::{aim, branch};
use rustmage as _;
use rustmage_core::{cards::*, engine::*};
const P: Player = Player::P0;
const D: Player = Player::P1;

fn equip(g: &mut Game, equipment: CardId, ability: u16, cost: u32, bearer: CardId) {
    let announce = Action::AnnounceActivate {
        card: equipment,
        ability,
        counter_payment: Counters::default(),
    };
    g.state.players[P.index()].mana = [0, 0, 0, 0, 0, cost - 1];
    reject(g, announce.clone());
    g.state.players[P.index()].mana = [0, 0, 0, 0, 0, cost];
    let mut combat = g.clone();
    combat.begin_step(Step::BeginCombat);
    reject(&mut combat, announce.clone());
    branch(g, announce);
    aim(g, Target::Card(bearer));
    pay(g);
    assert_eq!(g.state.players[P.index()].mana, [0; 6]);
    settle(g);
    assert_eq!(
        g.state.objects[equipment as usize].attached_to,
        Some(g.object_ref(bearer))
    );
}

#[test]
fn sword_re_equips_only_to_another_controlled_creature_and_moves_the_bonus() {
    let mut g = scenario(P);
    let sword = put(&mut g, P, "Bronze Sword", Zone::Hand);
    cast(&mut g, sword, None);
    settle(&mut g);
    let first = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let second = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    let enemy = put(&mut g, D, "Bear Cub", Zone::Battlefield);
    let mut illegal = g.clone();
    branch(
        &mut illegal,
        Action::AnnounceActivate {
            card: sword,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    reject(
        &mut illegal,
        Action::ChooseTarget {
            target: Target::Card(enemy),
        },
    );
    equip(&mut g, sword, 0, 3, first);
    assert_eq!(stats(&g, first), (4, 2));
    equip(&mut g, sword, 0, 3, second);
    assert_eq!(stats(&g, first), (2, 2));
    assert_eq!(stats(&g, second), (5, 3));
}

#[test]
fn shield_grants_an_untargeted_trigger_to_either_attacker_or_blocker() {
    for defend in [false, true] {
        let mut g = scenario(P);
        let shield = put(&mut g, P, "Mirror Shield", Zone::Battlefield);
        let bearer = put(&mut g, P, "Bear Cub", Zone::Battlefield);
        let snake = put(&mut g, D, "Moss Viper", Zone::Battlefield);
        equip(&mut g, shield, 0, 2, bearer);
        assert_eq!(stats(&g, bearer), (2, 4));
        assert!(g.keywords(bearer).contains(Keywords::HEXPROOF));
        let (attacker, blocker) = if defend {
            g.state.active = D;
            g.state.priority = D;
            (snake, bearer)
        } else {
            (bearer, snake)
        };
        g.begin_step(Step::BeginCombat);
        act(&mut g, Action::Pass);
        act(&mut g, Action::Pass);
        act(&mut g, Action::Attack { card: attacker });
        act(&mut g, Action::FinishAttackers);
        act(&mut g, Action::Pass);
        act(&mut g, Action::Pass);
        act(&mut g, Action::Block { blocker, attacker });
        branch(&mut g, Action::FinishBlockers);
        let trigger = g.state.stack.last().unwrap();
        assert_eq!(trigger.source.unwrap().object, g.object_ref(bearer));
        assert!(trigger.targets.is_empty());
        assert_eq!(trigger.controller, P);
        g.move_object(shield, Zone::Exile);
        assert_eq!(stats(&g, bearer), (2, 2));
        assert!(!g.keywords(bearer).contains(Keywords::HEXPROOF));
        settle(&mut g);
        assert_eq!(g.object_view(snake).zone, Zone::Graveyard);
        assert_eq!(g.object_view(bearer).damage, 0);
    }
}

#[test]
fn spear_removes_protections_on_opposing_permanents_present_at_resolution() {
    let mut g = scenario(P);
    let spear = put(&mut g, P, "Shadowspear", Zone::Battlefield);
    let bearer = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let divine = put(&mut g, D, "Nylea, Keen-Eyed", Zone::Battlefield);
    let knight = put(&mut g, D, "Knight of Malice", Zone::Battlefield);
    let strike = put(&mut g, P, "Defiant Strike", Zone::Hand);
    let target = Action::ChooseTarget {
        target: Target::Card(knight),
    };
    let mut before = g.clone();
    act(&mut before, Action::AnnounceCast { card: strike });
    reject(&mut before, target.clone());
    assert_eq!(g.object_view(divine).kinds, 32);
    assert!(g.keywords(divine).contains(Keywords::INDESTRUCTIBLE));
    equip(&mut g, spear, 1, 2, bearer);
    assert_eq!(stats(&g, bearer), (3, 3));
    assert!(
        g.keywords(bearer)
            .contains(Keywords::TRAMPLE.union(Keywords::LIFELINK))
    );
    let protection = Keywords::HEXPROOF_ABILITIES;
    g.grant_keyword_effects(&[bearer], g.object_ref(bearer), protection);
    let one = [0, 0, 0, 0, 0, 1];
    g.state.players[P.index()].mana = one;
    branch(
        &mut g,
        Action::Activate {
            card: spear,
            ability: 0,
            payment: one,
            target: None,
            counter_payment: Counters::default(),
        },
    );
    let land = put(&mut g, D, "Forest", Zone::Battlefield);
    g.grant_keyword_effects(&[land], g.object_ref(land), protection);
    settle(&mut g);
    assert!(g.keywords(bearer).contains(protection));
    assert!(!g.keywords(divine).contains(Keywords::INDESTRUCTIBLE));
    assert!(!g.keywords(land).intersects(protection));
    assert!(g.keywords(knight).contains(Keywords::FIRST_STRIKE));
    let mut during = g.clone();
    during.state.players[P.index()].mana = [1, 0, 0, 0, 0, 0];
    act(&mut during, Action::AnnounceCast { card: strike });
    branch(&mut during, target.clone());
    pay(&mut during);
    settle(&mut during);
    assert_eq!(during.state.players[P.index()].cards_drawn_this_turn, 1);
    let late = put(&mut g, D, "Island", Zone::Battlefield);
    g.grant_keyword_effects(&[late], g.object_ref(late), protection);
    assert!(g.keywords(late).contains(protection));
    g.finish_cleanup();
    assert!(g.keywords(divine).contains(Keywords::INDESTRUCTIBLE));
    assert_eq!(g.actor(), Some(D));
    act(&mut g, Action::Pass);
    g.state.players[P.index()].mana = [1, 0, 0, 0, 0, 0];
    act(&mut g, Action::AnnounceCast { card: strike });
    reject(&mut g, target);
}

#[test]
fn wings_sacrifice_creates_no_target_and_tracks_only_the_original_creature() {
    let mut g = scenario(P);
    let wings = put(&mut g, P, "Wings of Hubris", Zone::Battlefield);
    let bearer = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let sacrifice = Action::Activate {
        card: wings,
        ability: 0,
        payment: [0; 6],
        target: None,
        counter_payment: Counters::default(),
    };
    let mut empty = g.clone();
    branch(&mut empty, sacrifice.clone());
    settle(&mut empty);
    empty.begin_step(Step::End);
    empty.prepare_triggers();
    assert!(empty.state.stack.is_empty());
    equip(&mut g, wings, 1, 1, bearer);
    assert!(g.keywords(bearer).contains(Keywords::FLYING));
    branch(&mut g, sacrifice);
    assert_eq!(g.object_view(wings).zone, Zone::Graveyard);
    assert!(g.state.stack.last().unwrap().targets.is_empty());
    assert!(!g.keywords(bearer).contains(Keywords::FLYING));
    settle(&mut g);
    assert!(g.keywords(bearer).contains(Keywords::CANT_BE_BLOCKED));
    g.begin_step(Step::End);
    g.give_priority();
    g.prepare_triggers();
    let mut blink = g.clone();
    blink.move_object(bearer, Zone::Exile);
    blink.move_object(bearer, Zone::Battlefield);
    settle(&mut blink);
    assert_eq!(blink.object_view(bearer).zone, Zone::Battlefield);
    let mut stolen = g.clone();
    stolen.change_controller(stolen.object_ref(bearer), D);
    settle(&mut stolen);
    assert_eq!(stolen.object_view(bearer).zone, Zone::Battlefield);
    settle(&mut g);
    assert_eq!(g.object_view(bearer).zone, Zone::Graveyard);
}
