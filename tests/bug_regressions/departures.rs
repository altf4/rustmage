//! Self references and subtype restrictions on death triggers across sets.
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;

fn disenchant(g: &mut Game, card: CardId) {
    let removal = put(g, P, "Disenchant", Zone::Hand);
    cast(g, removal, Some(Target::Card(card)));
    act(g, Action::Pass);
    act(g, Action::Pass);
    assert_eq!(g.object_view(card).zone, Zone::Graveyard);
}

fn as_enchantment(name: &str) -> (Game, CardId) {
    let mut g = scenario(P);
    let source = put(&mut g, P, name, Zone::Battlefield);
    let aura = put(&mut g, P, "One with the Stars", Zone::Hand);
    cast(&mut g, aura, Some(Target::Card(source)));
    settle(&mut g);
    assert_eq!(g.object_view(source).kinds, ENCHANTMENT_KIND);
    (g, source)
}

fn target_opponent(g: &mut Game) {
    act(
        g,
        Action::ChooseTarget {
            target: Target::Player(P.other()),
        },
    );
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(g, Action::FinishTargets);
    }
}

#[test]
fn this_creature_still_refers_to_the_source_after_it_loses_its_type() {
    for name in ["Vengeful Bloodwitch", "Venerated Stormsinger"] {
        let (mut g, source) = as_enchantment(name);
        let other = put(&mut g, P, "Treasure Vault", Zone::Battlefield);
        disenchant(&mut g, other);
        settle(&mut g);
        assert_eq!(g.state.players[1].life, 20);
        disenchant(&mut g, source);
        if name == "Vengeful Bloodwitch" {
            target_opponent(&mut g);
        }
        settle(&mut g);
        assert_eq!(g.state.players[0].life, 21, "{name}");
        assert_eq!(g.state.players[1].life, 19, "{name}");
    }
}

#[test]
fn self_reference_does_not_waive_the_counter_condition() {
    let (game, source) = as_enchantment("Basri's Lieutenant");
    for (counter, expected) in [(CounterKind::Vigilance, 0), (CounterKind::PlusOne, 1)] {
        let mut g = game.clone();
        g.add_counter(source, counter, 1);
        disenchant(&mut g, source);
        settle(&mut g);
        assert_eq!(g.controlled_token_ids(P).count(), expected);
    }
}

#[test]
fn self_death_preserves_all_counter_kinds_after_the_source_changes_type() {
    let (mut g, host) = as_enchantment("Host of the Hereafter");
    let bear = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    g.add_counter(host, CounterKind::Flying, 1);
    disenchant(&mut g, host);
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(bear),
        },
    );
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(&mut g, Action::FinishTargets);
    }
    settle(&mut g);
    assert_eq!(g.counter_count(bear, CounterKind::Flying), 1);
}

#[test]
fn losing_creature_type_still_allows_the_self_death_mill_and_scry() {
    let (mut g, occultist) = as_enchantment("Selhoff Occultist");
    let top = g.top_library_card(P.other()).unwrap();
    disenchant(&mut g, occultist);
    target_opponent(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(top).zone, Zone::Graveyard);

    let (mut g, witch) = as_enchantment("Warteye Witch");
    let top = g.top_library_card(P).unwrap();
    disenchant(&mut g, witch);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    act(
        &mut g,
        Action::ArrangeLibrary {
            card: top,
            destination: LibraryDestination::Bottom,
        },
    );
    settle(&mut g);
    assert_eq!(g.state.players[P.index()].library.first(), Some(&top));
}

#[test]
fn goblin_and_goblin_creature_have_distinct_death_triggers() {
    let mut g = scenario(P);
    put(&mut g, P, "Boggart Cursecrafter", Zone::Battlefield);
    let mischief = put(&mut g, P, "Boggart Mischief", Zone::Battlefield);
    for (owner, expected) in [(P.other(), 20), (P, 19)] {
        let core = put(&mut g, owner, "Firdoch Core", Zone::Battlefield);
        disenchant(&mut g, core);
        settle(&mut g);
        assert_eq!(g.state.players[1].life, expected);
        assert_eq!(g.state.players[0].life, 20);
    }
    disenchant(&mut g, mischief);
    settle(&mut g);
    assert_eq!(g.state.players[1].life, 18);
    assert_eq!(g.state.players[0].life, 20);
}

#[test]
fn vampire_death_observers_offer_payment_for_a_kindred_artifact() {
    for name in ["Kalastria Highborn", "Crossway Troublemakers"] {
        let mut g = scenario(P);
        put(&mut g, P, name, Zone::Battlefield);
        let core = put(&mut g, P, "Firdoch Core", Zone::Battlefield);
        disenchant(&mut g, core);
        let targeted = name == "Kalastria Highborn";
        if targeted {
            target_opponent(&mut g);
        }
        act(&mut g, Action::Pass);
        act(&mut g, Action::Pass);
        if targeted {
            choose(&mut g, |a| matches!(a, Action::PayResolutionMana { .. }));
            settle(&mut g);
            assert_eq!(g.state.players[1].life, 18);
            assert_eq!(g.state.players[0].life, 22);
        } else {
            act(&mut g, Action::PayResolutionLife);
            settle(&mut g);
            assert_eq!(g.state.players[0].life, 18);
            assert_eq!(g.state.players[0].cards_drawn_this_turn, 1);
        }
    }
}
