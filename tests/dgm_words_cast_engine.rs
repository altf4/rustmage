//! A word change on a permanent follows its own abilities into casting and payment.
use crate::{
    activation,
    dgm_text_engine::{WORDS, change, rules},
    forks::branch,
    passes, pay_if_pending,
    support::*,
};
use Player::{P0 as P, P1 as Q};
use rustmage_core::{
    cards::{authored::CardRules, *},
    engine::*,
};
use std::sync::OnceLock;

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

#[test]
fn a_graveyard_borrower_cannot_rewrite_the_borrowed_verge_condition() {
    let _rules = rules();
    let mut g = scenario(P);
    let card = put(&mut g, P, "Mirran Safehouse", Zone::Battlefield);
    let land = put(&mut g, Q, "Gloomlake Verge", Zone::Graveyard);
    let action = Action::AnnounceGraveyardBorrowedMana {
        card,
        graveyard: g.object_ref(land),
        ability: 1,
        counter_payment: Counters::default(),
        production: [0, 0, 1, 0, 0, 0],
    };
    island_to_forest(&mut g, card);
    put(&mut g, P, "Forest", Zone::Battlefield);
    reject(&mut g, action.clone());
    put(&mut g, P, "Island", Zone::Battlefield);
    g.state.players[0].mana = [0; 6];
    branch(&mut g, action);
    pay_if_pending(&mut g);
    assert_eq!(g.state.players[0].mana, [0, 0, 1, 0, 0, 0]);
}

fn inherited_slot(g: &Game, source: CardId, donor: CardId, ability: u16) -> u64 {
    g.observe(P)
        .inherited_abilities
        .into_iter()
        .find(|row| {
            row.source == g.object_ref(source)
                && row.donor == g.object_ref(donor)
                && row.ability == ability
        })
        .unwrap()
        .slot
}

#[test]
fn inherited_devotion_uses_the_donors_word_before_and_after_the_tap() {
    let _rules = rules();
    let mut g = scenario(P);
    let marvin = put(&mut g, P, "Marvin, Murderous Mimic", Zone::Battlefield);
    let donor = put(&mut g, P, "Karametra's Acolyte", Zone::Battlefield);
    for _ in 0..2 {
        put(&mut g, P, "Wind Drake", Zone::Battlefield);
    }
    change(&mut g, donor);
    branch(
        &mut g,
        Action::ReplaceColorWord {
            from: ChoiceColor::Green,
            to: ChoiceColor::Blue,
        },
    );
    let slot = inherited_slot(&g, marvin, donor, 0);
    change(&mut g, marvin);
    branch(
        &mut g,
        Action::ReplaceColorWord {
            from: ChoiceColor::Green,
            to: ChoiceColor::Red,
        },
    );
    assert_eq!(slot, inherited_slot(&g, marvin, donor, 0));
    let source = g.object_ref(marvin);
    let action = |production| Action::AnnounceInheritedMana {
        source,
        slot,
        counter_payment: Counters::default(),
        production,
    };
    g.state.players[0].mana = [0; 6];
    reject(&mut g, action([0, 0, 0, 0, 1, 0]));
    branch(&mut g, action([0, 0, 0, 0, 2, 0]));
    pay_if_pending(&mut g);
    assert_eq!(g.state.players[0].mana, [0, 0, 0, 0, 2, 0]);
    assert!(g.object_view(marvin).tapped);
    assert!(!g.object_view(donor).tapped);
}

#[test]
fn reflected_mana_distinguishes_changed_and_printed_producers_in_one_inventory() {
    let _rules = rules();
    let mut g = scenario(P);
    let vitalist = put(&mut g, P, "Naga Vitalist", Zone::Battlefield);
    put(&mut g, P, "Forest", Zone::Battlefield);
    put(&mut g, P, "Cabal Stronghold", Zone::Battlefield);
    let land = put(&mut g, P, "Cabal Stronghold", Zone::Battlefield);
    let black = Action::ActivateMana {
        card: vitalist,
        ability: 0,
        counter_payment: Counters::default(),
        payment: [0; 6],
        production: [0, 0, 1, 0, 0, 0],
    };
    reject(&mut g, black.clone());
    change(&mut g, land);
    branch(
        &mut g,
        Action::ReplaceLandWord {
            from: BasicLandType::Swamp,
            to: BasicLandType::Forest,
        },
    );
    g.state.players[0].mana = [0; 6];
    branch(&mut g, black);
    assert_eq!(g.state.players[0].mana, [0, 0, 1, 0, 0, 0]);
}

// Reuse the two printed entry programs on a tap ability so that the donor
// can already have changed text when the ability goes on the stack.
fn picker_rules() -> fixture_rules::Guard {
    static TAPS: OnceLock<[ActivatedAbility; 2]> = OnceLock::new();
    static RULES: OnceLock<CardRules> = OnceLock::new();
    let picker = RULES.get_or_init(|| CardRules {
        effect: Effect::Creature(2, 1),
        activated: TAPS.get_or_init(|| {
            ["Airlift Chaplain", "Tezzeret's Gatebreaker"].map(|name| {
                ActivatedAbility::tap(Card::from_name(name).unwrap().triggers()[0].program)
            })
        }),
        ..CardRules::EMPTY
    });
    fixture_rules::activate(&[
        (Card::Shock, &WORDS),
        (Card::from_name("Goblin Piker").unwrap(), picker),
    ])
}

fn activate_picker(g: &mut Game, ability: u16, change_word: Action) {
    let marvin = put(g, P, "Marvin, Murderous Mimic", Zone::Battlefield);
    let donor = put(g, P, "Goblin Piker", Zone::Battlefield);
    change(g, donor);
    branch(g, change_word);
    let action = Action::AnnounceInheritedAbility {
        source: g.object_ref(marvin),
        slot: inherited_slot(g, marvin, donor, ability),
        counter_payment: Counters::default(),
    };
    branch(g, action);
    pay_if_pending(g);
    g.move_object(donor, Zone::Hand);
    g.move_object(marvin, Zone::Hand);
    passes(g);
}

#[test]
fn recovery_exposes_the_changed_land_filter_and_preserves_the_creature_alternative() {
    let _rules = picker_rules();
    let mut g = scenario(P);
    let old = put(&mut g, P, "Plains", Zone::Library);
    let island = put(&mut g, P, "Island", Zone::Library);
    let bear = put(&mut g, P, "Bear Cub", Zone::Library);
    activate_picker(
        &mut g,
        0,
        Action::ReplaceLandWord {
            from: BasicLandType::Plains,
            to: BasicLandType::Island,
        },
    );
    for viewer in [P, Q] {
        let view = g.observe(viewer).recovery_choice.unwrap();
        assert!(matches!(
            view.filter,
            MilledFilter::SubtypeOrKindsAtMost {
                subtype: "Island",
                ..
            }
        ));
        assert_eq!(view.candidates.len(), 2);
        assert!(view.candidates.contains(&g.object_ref(island)));
        assert!(view.candidates.contains(&g.object_ref(bear)));
    }
    let take = |card| Action::RecoverMilled {
        object: Some(g.object_ref(card)),
    };
    let forged = take(old);
    let allowed = take(island);
    reject(&mut g, forged);
    branch(&mut g, allowed);
    assert_eq!(g.object_view(island).zone, Zone::Hand);
    assert_eq!(g.object_view(old).zone, Zone::Graveyard);
}

#[test]
fn private_library_choice_keeps_the_changed_color_and_unchanged_artifact_clause() {
    let _rules = picker_rules();
    let mut g = scenario(P);
    let old = put(&mut g, P, "Wind Drake", Zone::Library);
    let card = put(&mut g, P, "Hill Giant", Zone::Library);
    let artifact = put(&mut g, P, "Candy Trail", Zone::Library);
    activate_picker(
        &mut g,
        1,
        Action::ReplaceColorWord {
            from: ChoiceColor::Blue,
            to: ChoiceColor::Red,
        },
    );
    let view = g.observe(P).library_selection.unwrap();
    assert!(!view.public && g.observe(Q).library_selection.is_none());
    assert_eq!(view.candidates.len(), 2);
    assert!(view.candidates.contains(&g.object_ref(card)));
    assert!(view.candidates.contains(&g.object_ref(artifact)));
    reject(&mut g, Action::SelectLibrary { card: old });
    branch(&mut g, Action::SelectLibrary { card });
    if g.legal_actions().contains(&Action::FinishLibrarySelection) {
        branch(&mut g, Action::FinishLibrarySelection);
    }
    assert_eq!(g.object_view(card).zone, Zone::Hand);
    assert_eq!(g.object_view(old).zone, Zone::Library);
}

#[test]
fn boast_counts_the_changed_color_for_candidates_and_all_fifteen_mana_symbols() {
    let _rules = rules();
    let mut g = scenario(P);
    let baron = put(&mut g, P, "Baron Helmut Zemo", Zone::Battlefield);
    // An accidental second substitution would count red instead of blue.
    use ChoiceColor::{Black, Blue, Red};
    for (from, to) in [(Blue, Red), (Black, Blue)] {
        change(&mut g, baron);
        branch(&mut g, Action::ReplaceColorWord { from, to });
    }
    crate::flows::attack(&mut g, baron);
    let mut blue = Vec::new();
    for name in ["Cavalier of Gales"; 4].into_iter().chain(["Cancel"]) {
        let id = put(&mut g, P, name, Zone::Graveyard);
        blue.push(g.object_ref(id));
    }
    let black = put(&mut g, P, "Dread Shade", Zone::Graveyard);
    reject(&mut g, activation(baron, 0));
    let last = put(&mut g, P, "Wind Drake", Zone::Graveyard);
    blue.push(g.object_ref(last));
    branch(&mut g, activation(baron, 0));
    let view = g.observe(P).additional_cost.unwrap();
    assert_eq!(
        view.kind,
        EffectChoiceKind::ExileGraveyardSymbols {
            color: Blue,
            minimum: 15
        }
    );
    assert_eq!(view.candidates, blue);
    assert!(g.observe(Q).additional_cost.is_none());
    let object = g.object_ref(black);
    reject(&mut g, Action::ChooseAdditionalCost { object });
    for &object in &blue {
        reject(&mut g, Action::FinishGraveyardSymbolCost);
        branch(&mut g, Action::ChooseAdditionalCost { object });
        reject(&mut g, Action::ChooseAdditionalCost { object });
    }
    branch(&mut g, Action::FinishGraveyardSymbolCost);
    branch(&mut g, Action::PayCosts { payment: [0; 6] });
    assert_eq!(g.object_view(black).zone, Zone::Graveyard);
    for object in &blue {
        assert_eq!(g.object_view(object.card).zone, Zone::Exile);
    }
    passes(&mut g);
    assert_eq!(
        g.observe(P).resolution_free_casts.unwrap().remaining.len(),
        blue.len()
    );
    branch(&mut g, Action::FinishResolutionCasts);
    reject(&mut g, activation(baron, 0));
}

#[test]
fn serpent_pays_blue_and_sacrifices_a_swamp_even_when_its_ability_is_borrowed() {
    let _rules = rules();
    let mut root = scenario(P);
    let serpent = put(&mut root, P, "Lochmere Serpent", Zone::Battlefield);
    let marvin = put(&mut root, P, "Marvin, Murderous Mimic", Zone::Battlefield);
    island_to_forest(&mut root, marvin);
    change(&mut root, serpent);
    branch(
        &mut root,
        Action::ReplaceLandWord {
            from: BasicLandType::Island,
            to: BasicLandType::Swamp,
        },
    );
    let borrowed = Action::AnnounceInheritedAbility {
        source: root.object_ref(marvin),
        slot: inherited_slot(&root, marvin, serpent, 0),
        counter_payment: Counters::default(),
    };
    let blue = [0, 1, 0, 0, 0, 0];
    let swamp = put(&mut root, P, "Swamp", Zone::Battlefield);
    let object = root.object_ref(swamp);
    for action in [activation(serpent, 0), borrowed] {
        let mut g = root.clone();
        g.state.players[0].mana = blue;
        branch(&mut g, action.clone());
        assert_eq!(g.observe(P).additional_cost.unwrap().candidates, [object]);
        branch(&mut g, Action::ChooseAdditionalCost { object });
        branch(&mut g, Action::PayCosts { payment: blue });
        assert_eq!(g.object_view(swamp).zone, Zone::Graveyard);
        assert_eq!(g.state.players[0].mana, [0; 6]);
        settle(&mut g);
        let mut other = root.clone();
        other.move_object(swamp, Zone::Hand);
        for name in ["Island", "Forest"] {
            put(&mut other, P, name, Zone::Battlefield);
        }
        reject(&mut other, action);
    }
}

#[test]
fn ripsaw_sacrifices_an_island_using_the_departed_equipments_trigger_text() {
    let _rules = rules();
    let mut g = scenario(P);
    let saw = put(&mut g, P, "Spiked Ripsaw", Zone::Battlefield);
    let bearer = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let forest = put(&mut g, P, "Forest", Zone::Battlefield);
    let island = put(&mut g, P, "Island", Zone::Battlefield);
    change(&mut g, saw);
    branch(
        &mut g,
        Action::ReplaceLandWord {
            from: BasicLandType::Forest,
            to: BasicLandType::Island,
        },
    );
    act(&mut g, activation(saw, 0));
    crate::forks::aim(&mut g, Target::Card(bearer));
    pay(&mut g);
    settle(&mut g);
    crate::flows::attack(&mut g, bearer);
    g.move_object(saw, Zone::Graveyard);
    passes(&mut g);
    let object = g.object_ref(forest);
    reject(&mut g, Action::Sacrifice { object });
    let object = g.object_ref(island);
    assert_eq!(g.observe(P).effect_choice.unwrap().candidates, [object]);
    branch(&mut g, Action::Sacrifice { object });
    settle(&mut g);
    assert!(g.on_battlefield(forest));
    assert_eq!(g.object_view(island).zone, Zone::Graveyard);
    assert!(g.keywords(bearer).contains(Keywords::TRAMPLE));
}
