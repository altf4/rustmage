use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};
const P: Player = Player::P0;
const Q: Player = Player::P1;

fn activate(card: CardId) -> Action {
    Action::AnnounceActivate {
        card,
        ability: 0,
        counter_payment: Counters::default(),
    }
}
fn aim(card: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(card),
    }
}

#[test]
fn chariot_moves_all_three_keywords_only_at_sorcery_speed() {
    let mut g = scenario(P);
    let gear = put(&mut g, P, "Chariot of Victory", Zone::Battlefield);
    let own = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let other = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    let foreign = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let mut end = g.clone();
    end.state.step = Step::End;
    reject(&mut end, activate(gear));
    let gifts = Keywords::HASTE
        .union(Keywords::FIRST_STRIKE)
        .union(Keywords::TRAMPLE);
    for (recipient, plain) in [(own, other), (other, own)] {
        g.state.players[P.index()].mana = [0, 0, 0, 0, 0, 1];
        act(&mut g, activate(gear));
        reject(&mut g, aim(foreign));
        act(&mut g, aim(recipient));
        pay(&mut g);
        settle(&mut g);
        assert_eq!(g.state.players[P.index()].mana, [0; 6]);
        assert_eq!(g.keywords(recipient), gifts);
        assert_eq!(g.keywords(plain), Keywords::NONE);
    }
    g.move_object(gear, Zone::Graveyard);
    assert_eq!(g.keywords(other), Keywords::NONE);
}

#[test]
fn quarters_hold_lasts_only_for_the_uninterrupted_tap_and_is_optional() {
    for tapped in [false, true] {
        let mut g = scenario(P);
        let quarters = put(&mut g, P, "Deserter's Quarters", Zone::Battlefield);
        let prisoner = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
        g.state.objects[prisoner as usize].tapped = tapped;
        g.state.players[P.index()].mana = [0, 0, 0, 0, 0, 5];
        reject(&mut g, activate(quarters));
        g.state.players[P.index()].mana[5] = 6;
        act(&mut g, activate(quarters));
        act(&mut g, aim(prisoner));
        pay(&mut g);
        assert_eq!(g.state.players[P.index()].mana, [0; 6]);
        assert!(g.object_view(quarters).tapped);
        settle(&mut g);
        g.state.active = Q;
        assert!(!g.untap_active_player());
        assert!(g.object_view(prisoner).tapped);
        let mut gone = g.clone();
        gone.move_object(quarters, Zone::Graveyard);
        assert!(!gone.untap_active_player());
        assert!(!gone.object_view(prisoner).tapped);
        g.untap_objects(&[prisoner], untap_rules::UntapCause::Effect);
        assert!(!g.object_view(prisoner).tapped);
        g.tap_objects_as(Q, &[prisoner]);
        g.state.active = P;
        assert!(g.untap_active_player());
        for accept in [false, true] {
            let mut branch = g.clone();
            act(&mut branch, Action::ChooseOptional { accept });
            assert_eq!(branch.object_view(quarters).tapped, !accept);
            if accept {
                branch.tap_objects_as(P, &[quarters]);
            }
            branch.state.active = Q;
            assert!(!branch.untap_active_player());
            assert_eq!(branch.object_view(prisoner).tapped, !accept);
        }
    }
}

#[test]
fn hall_announces_the_color_publicly_and_follows_its_controller() {
    let mut g = scenario(P);
    let hall = put(&mut g, P, "Hall of Triumph", Zone::Hand);
    let green = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    let both = put(&mut g, P, "Slippery Bogle", Zone::Battlefield);
    let red = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    let opposing = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    cast(&mut g, hall, None);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    assert_eq!(
        g.legal_actions()
            .iter()
            .filter(|a| matches!(a, Action::ChooseEntryValue { .. }))
            .count(),
        5
    );
    let value = EntryChoiceValue::Color(ChoiceColor::Green);
    act(&mut g, Action::ChooseEntryValue { value });
    settle(&mut g);
    for p in [P, Q] {
        let view = g.observe(p);
        assert_eq!(
            view.objects
                .iter()
                .find(|o| o.id == hall)
                .unwrap()
                .entry_choice,
            Some(value)
        );
    }
    assert_eq!(stats(&g, green), (3, 3));
    assert_eq!(stats(&g, both), (2, 2));
    assert_eq!(stats(&g, red), (3, 3));
    assert_eq!(stats(&g, opposing), (2, 2));
    g.change_controller(g.object_ref(hall), Q);
    assert_eq!(stats(&g, opposing), (3, 3));
    assert_eq!(stats(&g, both), (1, 1));
    g.move_object(hall, Zone::Hand);
    assert_eq!(stats(&g, opposing), (2, 2));
}

#[test]
fn confluence_pays_a_life_for_every_color_and_funds_an_otherwise_unpayable_spell() {
    let mut g = scenario(P);
    let land = put(&mut g, P, "Mana Confluence", Zone::Battlefield);
    g.state.players[P.index()].mana = [0; 6];
    let produce = |index| Action::ActivateMana {
        card: land,
        ability: 0,
        payment: [0; 6],
        counter_payment: Counters::default(),
        production: std::array::from_fn(|i| u32::from(i == index)),
    };
    reject(&mut g, produce(5));
    for i in 0..5 {
        let mut branch = g.clone();
        act(&mut branch, produce(i));
        assert_eq!(branch.state.players[P.index()].life, 19);
        assert_eq!(
            branch.state.players[P.index()].mana,
            std::array::from_fn(|k| u32::from(k == i))
        );
        assert!(branch.object_view(land).tapped);
        reject(&mut branch, produce(i));
    }
    let elves = put(&mut g, P, "Llanowar Elves", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card: elves });
    act(&mut g, produce(4));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.state.players[P.index()].life, 19);
    assert_eq!(g.state.players[P.index()].mana, [0; 6]);
    assert!(g.on_battlefield(elves));
}
