//! Played scenarios for Magic Origins white and blue cards.
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;

#[track_caller]
fn passes(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn target(card: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(card),
    }
}

fn scry(game: &mut Game, player: Player, count: usize, destination: LibraryDestination) {
    let view = game.observe(player).library_choice.unwrap();
    assert!(!view.surveil);
    assert_eq!(view.remaining.len(), count);
    assert!(game.observe(player.other()).library_choice.is_none());
    for object in view.remaining {
        act(
            game,
            Action::ArrangeLibrary {
                card: object.id,
                destination,
            },
        );
    }
}

#[test]
fn anchor_to_the_aether_returns_a_borrowed_creature_to_its_owner_then_scries() {
    let mut game = scenario(P);
    let creature = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    let reference = game.object_ref(creature);
    game.record_control(reference, P, None);
    let looked = put(&mut game, P, "Shock", Zone::Library);
    let spell = put(&mut game, P, "Anchor to the Aether", Zone::Hand);
    cast(&mut game, spell, Some(Target::Card(creature)));
    let mut missing = game.clone();
    missing.move_object(creature, Zone::Exile);
    settle(&mut missing);
    assert!(missing.observe(P).library_choice.is_none());
    passes(&mut game);
    assert_eq!(
        game.state.players[Q.index()].library.last(),
        Some(&creature)
    );
    scry(&mut game, P, 1, LibraryDestination::Bottom);
    assert_eq!(game.state.players[P.index()].library.first(), Some(&looked));
}

#[test]
fn calculated_dismissal_scries_even_if_its_tax_is_paid_and_checks_mastery_late() {
    let mut game = scenario(Q);
    put(&mut game, P, "Opt", Zone::Graveyard);
    let second = put(&mut game, P, "Divination", Zone::Graveyard);
    let shock = put(&mut game, Q, "Shock", Zone::Hand);
    let spell = put(&mut game, P, "Calculated Dismissal", Zone::Hand);
    cast(&mut game, shock, Some(Target::Player(P)));
    act(&mut game, Action::Pass);
    cast(&mut game, spell, Some(Target::Spell(shock)));
    let mut below = game.clone();
    below.move_object(second, Zone::Exile);
    passes(&mut below);
    act(&mut below, Action::DeclineResolutionMana);
    settle(&mut below);
    assert_eq!(below.state.players[P.index()].life, STARTING_LIFE);

    passes(&mut game);
    choose(
        &mut game,
        |action| matches!(action, Action::PayResolutionMana { payment } if payment.iter().sum::<u32>() == 3),
    );
    scry(&mut game, P, 2, LibraryDestination::Top);
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].life, STARTING_LIFE - 2);
}

#[test]
fn displacement_wave_uses_exact_x_and_excludes_lands() {
    for value in [0, 2] {
        let mut game = scenario(P);
        let zero = put(&mut game, P, "Ornithopter", Zone::Battlefield);
        let two = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
        let above = put(&mut game, P, "Hill Giant", Zone::Battlefield);
        let land = put(&mut game, Q, "Scene of the Crime", Zone::Battlefield);
        let before = game.object_ref(two);
        game.record_control(before, P, None);
        game.state.objects[two as usize].gained_keywords = Keywords::SHROUD;
        let spell = put(&mut game, P, "Displacement Wave", Zone::Hand);
        act(&mut game, Action::AnnounceCast { card: spell });
        act(&mut game, Action::ChooseX { value });
        pay(&mut game);
        settle(&mut game);
        assert_eq!(game.object_view(zero).zone, Zone::Hand);
        assert_eq!(game.object_view(two).zone == Zone::Hand, value == 2);
        assert_eq!(game.object_view(two).owner, Q);
        assert!(game.on_battlefield(above) && game.on_battlefield(land));
    }
}

#[test]
fn hydrolash_changes_attacker_power_and_draws_even_with_no_attackers() {
    for attacking in [false, true] {
        let mut game = scenario(Q);
        let bear = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
        let idle = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
        let spell = put(&mut game, P, "Hydrolash", Zone::Hand);
        if attacking {
            game.state.pending = Pending::Attackers;
            game.state.step = Step::DeclareAttackers;
            act(&mut game, Action::Attack { card: bear });
            act(&mut game, Action::FinishAttackers);
        }
        act(&mut game, Action::Pass);
        cast(&mut game, spell, None);
        settle(&mut game);
        assert_eq!(game.object_view(bear).power, if attacking { 0 } else { 2 });
        assert_eq!(game.object_view(bear).toughness, 2);
        assert_eq!(game.object_view(idle).power, 3);
        assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 1);
    }
}

#[test]
fn into_the_void_may_select_zero_and_returns_each_surviving_target_to_its_owner() {
    let mut game = scenario(P);
    let a = put(&mut game, P, "Ornithopter", Zone::Battlefield);
    let b = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    let spell = put(&mut game, P, "Into the Void", Zone::Hand);
    let mut empty = game.clone();
    announce(&mut empty, spell, &[]);
    settle(&mut empty);
    assert!(empty.on_battlefield(a) && empty.on_battlefield(b));

    act(&mut game, Action::AnnounceCast { card: spell });
    act(&mut game, target(a));
    reject(&mut game, target(a));
    act(&mut game, target(b));
    pay(&mut game);
    let mut one = game.clone();
    one.move_object(a, Zone::Exile);
    settle(&mut one);
    assert_eq!(one.object_view(b).zone, Zone::Hand);
    assert_eq!(one.object_view(a).zone, Zone::Exile);
    settle(&mut game);
    for (id, owner) in [(a, P), (b, Q)] {
        let view = game.object_view(id);
        assert_eq!((view.zone, view.owner), (Zone::Hand, owner));
    }
}

#[test]
fn swift_reckoning_needs_live_mastery_off_turn_and_a_tapped_creature() {
    let mut game = scenario(Q);
    let bears = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    let idle = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    let spell = put(&mut game, P, "Swift Reckoning", Zone::Hand);
    game.state.objects[bears as usize].tapped = true;
    put(&mut game, P, "Opt", Zone::Graveyard);
    act(&mut game, Action::Pass);
    reject(&mut game, Action::AnnounceCast { card: spell });
    put(&mut game, P, "Divination", Zone::Graveyard);
    act(&mut game, Action::AnnounceCast { card: spell });
    reject(&mut game, target(idle));
    act(&mut game, target(bears));
    pay(&mut game);
    let mut untapped = game.clone();
    untapped.state.objects[bears as usize].tapped = false;
    settle(&mut untapped);
    assert!(untapped.on_battlefield(bears));
    settle(&mut game);
    assert_eq!(game.object_view(bears).zone, Zone::Graveyard);
}
