//! A word change on a permanent follows its own abilities into casting and payment.
use crate::{
    activation,
    dgm_text_engine::{change, rules},
    forks::branch,
    support::*,
};
use Player::{P0 as P, P1 as Q};
use rustmage_core::{cards::*, engine::*};

fn island_to_forest(g: &mut Game, id: CardId) {
    change(g, id);
    branch(
        g,
        Action::ReplaceLandWord {
            from: BasicLandType::Island,
            to: BasicLandType::Forest,
        },
    );
}

#[test]
fn exile_permission_reads_the_changed_color_on_the_card_or_the_proposed_spell() {
    let _rules = rules();
    for (ability, physical) in [(1, true), (2, false)] {
        let mut g = scenario(P);
        let source = put(&mut g, P, "Chandra, Dressed to Kill", Zone::Battlefield);
        g.add_counter(source, CounterKind::Loyalty, 7);
        change(&mut g, source);
        branch(
            &mut g,
            Action::ReplaceColorWord {
                from: ChoiceColor::Red,
                to: ChoiceColor::Green,
            },
        );
        let red = put(&mut g, P, "Hill Giant", Zone::Library);
        let card = put(&mut g, P, "Questing Druid // Seek the Beast", Zone::Library);
        branch(&mut g, activation(source, ability));
        pay(&mut g);
        settle(&mut g);
        assert_eq!(g.on_battlefield(source), physical);
        assert_eq!(g.object_view(card).zone, Zone::Exile);
        assert!(g.legal_actions().contains(&Action::AnnounceExile { card }));
        let adventure = Action::AnnounceAdventure { card };
        if physical {
            branch(&mut g, adventure);
        } else {
            assert_eq!(g.object_view(red).zone, Zone::Exile);
            reject(&mut g, Action::AnnounceExile { card: red });
            reject(&mut g, adventure);
            branch(&mut g, Action::AnnounceExile { card });
        }
    }
}

#[test]
fn defiler_offer_checks_green_but_still_reduces_only_a_blue_symbol() {
    let _rules = rules();
    let mut g = scenario(P);
    let defiler = put(&mut g, P, "Defiler of Dreams", Zone::Battlefield);
    change(&mut g, defiler);
    branch(
        &mut g,
        Action::ReplaceColorWord {
            from: ChoiceColor::Blue,
            to: ChoiceColor::Green,
        },
    );
    let wall = put(&mut g, P, "Academy Wall", Zone::Hand);
    g.state.players[0].mana = [0, 0, 0, 0, 0, 2];
    reject(&mut g, Action::AnnounceCast { card: wall });
    let bear = put(&mut g, P, "Bear Cub", Zone::Hand);
    g.state.players[0].mana = [0, 0, 0, 0, 0, 1];
    reject(&mut g, Action::AnnounceCast { card: bear });
    g.state.players[0].mana = [0, 0, 0, 0, 1, 1];
    branch(&mut g, Action::AnnounceCast { card: bear });
    assert_eq!(g.observe(P).defiler_offer.unwrap().source.card, defiler);
    branch(&mut g, Action::ChooseDefiler { pay: false });
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 1);

    let card = put(&mut g, P, "Merfolk Mistbinder", Zone::Hand);
    g.state.players[0].mana = [0, 0, 0, 0, 1, 0];
    branch(&mut g, Action::AnnounceCast { card });
    assert_eq!(g.observe(P).defiler_offer.unwrap().color, ChoiceColor::Blue);
    reject(&mut g, Action::ChooseDefiler { pay: false });
    branch(&mut g, Action::ChooseDefiler { pay: true });
    for _ in 0..12 {
        if g.state.pending == Pending::Priority {
            break;
        }
        choose(&mut g, |action| {
            matches!(
                action,
                Action::BeginOrderedCosts | Action::ChooseCastCost { .. } | Action::PayCosts { .. }
            )
        });
    }
    settle(&mut g);
    assert!(g.on_battlefield(card));
    assert_eq!(g.state.players[0].life, 18);
    assert_eq!(g.state.players[0].mana, [0; 6]);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 2);
}

#[test]
fn verge_guard_distinguishes_two_printed_copies_during_cast_and_payment() {
    let _rules = rules();
    let black = |card| Action::ActivateMana {
        card,
        ability: 1,
        counter_payment: Counters::default(),
        payment: [0; 6],
        production: [0, 0, 1, 0, 0, 0],
    };
    for (name, changed, ordinary) in [
        ("Island", false, true),
        ("Forest", true, false),
        ("Swamp", true, true),
    ] {
        let mut g = scenario(P);
        let verge = put(&mut g, P, "Gloomlake Verge", Zone::Battlefield);
        let copy = put(&mut g, P, "Gloomlake Verge", Zone::Battlefield);
        island_to_forest(&mut g, verge);
        let enabler = put(&mut g, P, name, Zone::Battlefield);
        g.state.objects[enabler as usize].tapped = true;
        g.state.players[0].mana = [0; 6];
        let actions = g.legal_actions();
        assert_eq!(actions.contains(&black(verge)), changed);
        assert_eq!(actions.contains(&black(copy)), ordinary);
        g.state.objects[copy as usize].tapped = true;
        let card = put(&mut g, P, "Typhoid Rats", Zone::Hand);
        if changed {
            branch(&mut g, Action::AnnounceCast { card });
            branch(&mut g, black(verge));
            pay(&mut g);
            settle(&mut g);
            assert!(g.on_battlefield(card));
        } else {
            reject(&mut g, black(verge));
            reject(&mut g, Action::AnnounceCast { card });
        }
    }
}

#[test]
fn guardian_uses_the_trigger_word_and_the_departed_lands_last_type() {
    let _rules = rules();
    for (name, skip) in [("Forest", true), ("Island", false)] {
        let mut g = scenario(P);
        let guardian = put(&mut g, P, "Guardian of Tazeem", Zone::Battlefield);
        let bear = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
        island_to_forest(&mut g, guardian);
        let card = put(&mut g, P, name, Zone::Hand);
        act(&mut g, Action::PlayLand { card });
        branch(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(bear),
            },
        );
        g.move_object(guardian, Zone::Hand);
        g.move_object(card, Zone::Hand);
        settle(&mut g);
        assert!(g.object_view(bear).tapped);
        g.finish_cleanup();
        assert_eq!(g.object_view(bear).tapped, skip);
    }
}

#[test]
fn source_color_change_and_activation_guard_read_the_same_changed_word() {
    let _rules = rules();
    let mut g = scenario(P);
    let source = put(&mut g, P, "Surge Engine", Zone::Battlefield);
    change(&mut g, source);
    branch(
        &mut g,
        Action::ReplaceColorWord {
            from: ChoiceColor::Blue,
            to: ChoiceColor::Red,
        },
    );
    reject(&mut g, activation(source, 2));
    g.state.players[0].mana = [0, 4, 0, 0, 0, 6];
    for ability in 0..=2 {
        branch(&mut g, activation(source, ability));
        pay(&mut g);
        settle(&mut g);
        if ability == 1 {
            assert_eq!(g.object_view(source).colors, colors::RED);
        }
    }
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 3);
    assert_eq!(g.state.players[0].mana, [0; 6]);
}
