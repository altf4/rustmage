//! Untapping, payment at resolution and both paths to the enchantment Centaur.
use crate::{forks::*, support::*};
use rustmage_core::{cards::*, engine::*};

pub(super) const P: Player = Player::P0;
pub(super) const Q: Player = Player::P1;

#[track_caller]
pub(super) fn passes(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}

pub(super) fn target(card: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(card),
    }
}

pub(super) fn activate(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}

#[track_caller]
pub(super) fn play(g: &mut Game, p: Player, name: &str, recipient: Option<CardId>) -> CardId {
    let id = put(g, p, name, Zone::Hand);
    cast(g, id, recipient.map(Target::Card));
    settle(g);
    id
}

pub(super) fn tokens(g: &Game) -> Vec<CardId> {
    g.state
        .objects
        .iter()
        .enumerate()
        .filter(|(_, o)| o.zone == Zone::Battlefield && o.is_token())
        .map(|(i, _)| i as CardId)
        .collect()
}

fn check_centaurs(g: &Game, n: usize) {
    let created = tokens(g);
    assert_eq!(created.len(), n);
    for id in created {
        let v = g.object_view(id);
        assert_eq!((v.power, v.toughness, v.controller), (3, 3, P));
        assert_eq!(
            (v.colors, v.kinds),
            (colors::GREEN, CREATURE_KIND | ENCHANTMENT_KIND)
        );
        assert!(v.has_subtype("Centaur"));
        assert!(!g.object_has_rules_abilities(id));
        assert!(g.state.objects[id as usize].summoning_sick);
    }
}

#[test]
fn intervention_makes_both_centaurs_before_the_turn_dependent_private_scry() {
    for active in [P, Q] {
        let mut g = scenario(active);
        let card = put(&mut g, P, "Fated Intervention", Zone::Hand);
        let second = put(&mut g, P, "Island", Zone::Library);
        let top = put(&mut g, P, "Swamp", Zone::Library);
        if active == Q {
            act(&mut g, Action::Pass);
        }
        cast(&mut g, card, None);
        passes(&mut g);
        check_centaurs(&g, 2);
        assert!(g.observe(Q).library_choice.is_none());
        if active == P {
            let scry = g.observe(P).library_choice.unwrap();
            assert_eq!(scry.remaining.len(), 2);
            branch(
                &mut g,
                Action::ArrangeLibrary {
                    card: top,
                    destination: LibraryDestination::Bottom,
                },
            );
            branch(
                &mut g,
                Action::ArrangeLibrary {
                    card: second,
                    destination: LibraryDestination::Top,
                },
            );
            assert_eq!(g.state.players[0].library.first(), Some(&top));
            assert_eq!(g.state.players[0].library.last(), Some(&second));
        } else {
            assert!(g.observe(P).library_choice.is_none());
            assert_eq!(g.state.players[0].library.last(), Some(&top));
        }
        settle(&mut g);
    }
}

fn untap(g: &mut Game, follower: CardId, recipient: CardId) {
    act(g, activate(follower, 0));
    reject(g, target(follower));
    aim(g, Target::Card(recipient));
    pay(g);
    assert!(g.object_view(follower).tapped);
    passes(g);
    assert!(!g.object_view(recipient).tapped);
}

#[test]
fn follower_untaps_other_permanents_and_raiders_pay_after_leaving() {
    let mut g = scenario(P);
    let raiders = play(&mut g, P, "Pheres-Band Raiders", None);
    let fresh = play(&mut g, P, "Kiora's Follower", None);
    assert_eq!(stats(&g, raiders), (5, 5));
    assert_eq!(stats(&g, fresh), (2, 2));
    reject(&mut g, activate(fresh, 0));
    let ready = put(&mut g, P, "Kiora's Follower", Zone::Battlefield);
    let land = put(&mut g, Q, "Island", Zone::Battlefield);
    g.state.objects[land as usize].tapped = true;
    let mut other = g.clone();
    untap(&mut other, ready, land);
    let mut already = g.clone();
    untap(&mut already, ready, raiders);
    assert!(already.state.stack.is_empty());
    g.state.objects[raiders as usize].tapped = true;
    untap(&mut g, ready, raiders);
    assert_eq!(g.state.stack.len(), 1);
    g.move_object(raiders, Zone::Exile);
    let payment = [0, 0, 0, 0, 1, 2];
    g.state.players[0].mana = payment;
    passes(&mut g);
    let mut decline = g.clone();
    branch(&mut decline, Action::DeclineResolutionMana);
    settle(&mut decline);
    check_centaurs(&decline, 0);
    assert_eq!(decline.state.players[0].mana, payment);
    reject(
        &mut g,
        Action::PayResolutionMana {
            payment: [0, 0, 0, 0, 0, 2],
        },
    );
    branch(&mut g, Action::PayResolutionMana { payment });
    settle(&mut g);
    assert_eq!(g.state.players[0].mana, [0; 6]);
    check_centaurs(&g, 1);
}

#[test]
fn siren_discards_privately_before_milling_even_when_the_hand_runs_out() {
    let mut g = scenario(Q);
    let siren = put(&mut g, P, "Siren of the Silent Song", Zone::Battlefield);
    assert!(g.keywords(siren).contains(Keywords::FLYING));
    assert_eq!(stats(&g, siren), (2, 1));
    g.state.objects[siren as usize].tapped = true;
    put(&mut g, Q, "Leyline of Sanctity", Zone::Battlefield);
    let first = put(&mut g, Q, "Swamp", Zone::Hand);
    let second = put(&mut g, Q, "Bear Cub", Zone::Hand);
    let later = put(&mut g, Q, "Plains", Zone::Library);
    let top = put(&mut g, Q, "Island", Zone::Library);
    g.state.step = Step::End;
    passes(&mut g);
    assert_eq!((g.state.active, g.state.step), (P, Step::Upkeep));
    assert_eq!(g.state.stack.len(), 1);
    passes(&mut g);
    assert_eq!(g.actor(), Some(Q));
    assert!(!g.observe(P).known_hand.contains(&g.object_ref(second)));
    assert_eq!(g.object_view(top).zone, Zone::Library);
    branch(&mut g, Action::Discard { card: second });
    settle(&mut g);
    assert_eq!(g.object_view(first).zone, Zone::Hand);
    for id in [second, top] {
        assert_eq!(g.object_view(id).zone, Zone::Graveyard);
    }
    g.move_object(first, Zone::Exile);
    let follower = put(&mut g, P, "Kiora's Follower", Zone::Battlefield);
    g.state.objects[siren as usize].tapped = true;
    untap(&mut g, follower, siren);
    settle(&mut g);
    assert_eq!(g.object_view(later).zone, Zone::Graveyard);
}
