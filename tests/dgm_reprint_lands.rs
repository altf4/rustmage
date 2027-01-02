//! Dragon's Maze Guildgates and Maze's End use their existing Foundations definitions.
use crate::{activation, forks::branch, passes, support::*};
use ChoiceColor::{Black, Blue, Green, Red, White};
use Player::{P0 as P, P1 as Q};
use Zone::{Battlefield, Hand, Library};
use rustmage_core::{cards::*, engine::*};

const GATES: [(&str, [ChoiceColor; 2]); 10] = [
    ("Azorius Guildgate", [White, Blue]),
    ("Boros Guildgate", [Red, White]),
    ("Dimir Guildgate", [Blue, Black]),
    ("Golgari Guildgate", [Black, Green]),
    ("Gruul Guildgate", [Red, Green]),
    ("Izzet Guildgate", [Blue, Red]),
    ("Orzhov Guildgate", [White, Black]),
    ("Rakdos Guildgate", [Black, Red]),
    ("Selesnya Guildgate", [Green, White]),
    ("Simic Guildgate", [Green, Blue]),
];

fn mana(card: CardId, index: usize) -> Action {
    let mut production = [0; 6];
    production[index] = 1;
    Action::ActivateMana {
        card,
        ability: 0,
        payment: [0; 6],
        counter_payment: Counters::default(),
        production,
    }
}

#[test]
fn all_ten_guildgates_enter_tapped_and_give_the_controller_exactly_two_colors() {
    for (name, colors) in GATES {
        let mut g = scenario(P);
        let card = put(&mut g, P, name, Hand);
        branch(&mut g, Action::PlayLand { card });
        let gate = g.object_view(card);
        assert!(gate.card.is_land() && !gate.card.is_basic_land(), "{name}");
        assert!(gate.has_subtype("Gate") && gate.tapped, "{name}");
        for basic in ["Plains", "Island", "Swamp", "Mountain", "Forest"] {
            assert!(!gate.has_subtype(basic), "{name}");
        }
        for color in colors {
            reject(&mut g, mana(card, color.index()));
        }

        g.change_controller(gate.reference, Q);
        g.finish_cleanup();
        assert_eq!(g.actor(), Some(Q));
        assert!(!g.object_view(card).tapped);
        reject(&mut g, Action::TapMana { card });
        for index in 0..6 {
            let action = mana(card, index);
            if !colors.iter().any(|color| color.index() == index) {
                reject(&mut g, action);
                continue;
            }
            let mut tapped = g.clone();
            branch(&mut tapped, action);
            let mut expected = [0; 6];
            expected[index] = 1;
            assert_eq!(tapped.state.players[1].mana, expected, "{name}");
            assert_eq!(tapped.state.players[0].mana, [0; 6]);
            assert!(tapped.object_view(card).tapped && tapped.state.stack.is_empty());
            for color in colors {
                reject(&mut tapped, mana(card, color.index()));
            }
        }
        act(&mut g, Action::Pass);
        assert_eq!(g.actor(), Some(P));
        for color in colors {
            reject(&mut g, mana(card, color.index()));
        }
    }
}

#[test]
fn mazes_end_enters_tapped_and_its_colorless_mana_cannot_fund_its_own_tap_cost() {
    let mut g = scenario(P);
    let card = put(&mut g, P, "Maze's End", Hand);
    branch(&mut g, Action::PlayLand { card });
    assert!(g.object_view(card).tapped);
    assert!(!g.object_view(card).has_subtype("Gate"));
    reject(&mut g, mana(card, 5));
    reject(&mut g, activation(card, 1));
    g.finish_cleanup();
    g.finish_cleanup();
    g.state.players[0].mana = [0, 0, 0, 0, 0, 2];
    reject(&mut g, activation(card, 1));
    for color in ChoiceColor::ALL {
        reject(&mut g, mana(card, color.index()));
    }
    branch(&mut g, mana(card, 5));
    assert!(g.object_view(card).tapped && g.state.stack.is_empty());
    assert_eq!(g.state.players[0].mana, [0, 0, 0, 0, 0, 3]);
    reject(&mut g, activation(card, 1));
}

fn activate_maze(g: &mut Game, card: CardId) {
    let payment = [1, 0, 0, 1, 0, 1];
    g.state.players[0].mana = payment;
    let object = g.object_ref(card);
    branch(g, activation(card, 1));
    assert_eq!(g.state.pending, Pending::AdditionalCost { player: P });
    reject(g, Action::Pass);
    let returns: Vec<_> = g
        .legal_actions()
        .into_iter()
        .filter_map(|action| match action {
            Action::ChooseAdditionalCost { object } => Some(object),
            _ => None,
        })
        .collect();
    assert_eq!(returns, [object]);
    branch(g, Action::ChooseAdditionalCost { object });
    assert_eq!(g.state.pending, Pending::PayCosts { player: P });
    assert!(g.on_battlefield(card) && g.state.stack.is_empty());
    reject(g, Action::Pass);
    reject(g, mana(card, 5));
    reject(
        g,
        Action::PayCosts {
            payment: [1, 0, 0, 1, 0, 0],
        },
    );
    branch(g, Action::PayCosts { payment });
    assert_eq!(g.state.players[0].mana, [0; 6]);
    assert_eq!(g.object_view(card).zone, Hand);
    assert_ne!(g.object_ref(card), object);
    assert_eq!(g.state.pending, Pending::Priority);
    for player in [P, Q] {
        let view = g.observe(player);
        assert_eq!(view.stack.len(), 1);
        assert_eq!(view.stack[0].controller, P);
        assert_eq!(view.stack[0].source.unwrap().object, object);
        assert!(
            view.stack[0].source_tapped,
            "the tap cost preceded the return"
        );
        assert!(view.search_choice.is_none());
    }
}

#[test]
fn mazes_end_returns_to_its_owner_before_a_response_even_on_the_opponents_turn() {
    let mut g = scenario(Q);
    let maze = put(&mut g, Q, "Maze's End", Battlefield);
    let counter = put(&mut g, Q, "Tale's End", Hand);
    let gate = put(&mut g, P, GATES[0].0, Library);
    g.change_controller(g.object_ref(maze), P);
    reject(&mut g, activation(maze, 1));
    act(&mut g, Action::Pass);
    activate_maze(&mut g, maze);
    assert_eq!(g.hand_count(Q), 2);
    assert_eq!(g.hand_count(P), 0);
    let mut resolved = g.clone();
    passes(&mut resolved);
    assert_eq!(resolved.actor(), Some(P));
    branch(&mut resolved, Action::ChooseSearch { card: gate });
    branch(&mut resolved, Action::FinishSearch);
    assert!(resolved.on_battlefield(gate) && resolved.object_view(gate).tapped);
    assert_eq!(resolved.object_view(gate).controller, P);

    let rng = g.state.rng;
    let ability = g.state.stack[0].id;
    act(&mut g, Action::Pass);
    cast(&mut g, counter, Some(Target::Stack(ability)));
    passes(&mut g);
    assert!(g.state.stack.is_empty());
    assert_eq!(g.object_view(maze).zone, Hand);
    assert_eq!(g.object_view(gate).zone, Library);
    assert_eq!(g.state.rng, rng);
}

fn finish_search(g: &mut Game, found: Option<CardId>) {
    let mut rng = g.state.rng;
    let mut expected = g.state.players[0].library.to_vec();
    expected.retain(|&id| Some(id) != found);
    rng.shuffle(&mut expected);
    branch(g, Action::FinishSearch);
    assert_eq!(g.state.rng, rng);
    assert_eq!(&g.state.players[0].library[..], expected.as_slice());
    assert!(g.observe(P).search_choice.is_none());
    assert!(g.observe(Q).search_choice.is_none());
}

#[test]
fn mazes_end_private_gate_selection_shuffles_on_a_hit_or_miss_and_preserves_the_land_play() {
    let mut g = scenario(P);
    let maze = put(&mut g, P, "Maze's End", Battlefield);
    let other = put(&mut g, P, "Maze's End", Library);
    let foreign = put(&mut g, Q, GATES[2].0, Library);
    let [a, b] = [0, 1].map(|i| put(&mut g, P, GATES[i].0, Library));
    activate_maze(&mut g, maze);
    reject(&mut g, Action::PlayLand { card: maze });
    passes(&mut g);
    let view = g.observe(P).search_choice.unwrap();
    assert_eq!(view.filter, SearchFilter::Subtype("Gate"));
    assert_eq!((view.minimum, view.maximum), (0, 1));
    assert_eq!(view.destination, SearchDestination::Battlefield);
    assert!(view.cards.iter().any(|row| row.id == a));
    assert!(!view.cards.iter().any(|row| row.id == foreign));
    assert!(g.observe(Q).search_choice.is_none());
    for card in [other, foreign, g.state.players[0].library[0]] {
        reject(&mut g, Action::ChooseSearch { card });
    }

    let mut alternative = g.clone();
    branch(&mut alternative, Action::ChooseSearch { card: b });
    let mut found = g.clone();
    branch(&mut found, Action::ChooseSearch { card: a });
    assert_eq!(found.observe(P).search_choice.unwrap().selected, [a]);
    assert_eq!(found.object_view(a).zone, Library);
    assert_eq!(
        serde_json::to_value(found.observe(Q)).unwrap(),
        serde_json::to_value(alternative.observe(Q)).unwrap()
    );
    reject(&mut found, Action::ChooseSearch { card: b });
    finish_search(&mut found, Some(a));
    let public = found.observe(Q);
    assert!(
        public
            .objects
            .iter()
            .any(|row| row.id == a && row.zone == Battlefield && row.tapped)
    );
    assert!(!public.objects.iter().any(|row| row.id == b));
    finish_search(&mut g, None);
    assert_eq!(g.object_view(a).zone, Library);
    for game in [&mut found, &mut g] {
        assert_eq!(game.outcome(), None);
        branch(game, Action::PlayLand { card: maze });
        assert!(game.object_view(maze).tapped);
    }
}

#[test]
fn mazes_end_counts_only_different_current_names_and_includes_the_new_gate() {
    let mut g = scenario(P);
    let maze = put(&mut g, P, "Maze's End", Battlefield);
    for &(name, _) in &GATES[..9] {
        put(&mut g, P, name, Battlefield);
    }
    put(&mut g, P, GATES[0].0, Battlefield);
    let opposing = put(&mut g, P, GATES[9].0, Battlefield);
    g.change_controller(g.object_ref(opposing), Q);
    // Two more physical copies of the missing Gate have different copiable names.
    for name in ["", GATES[0].0] {
        let gate = put(&mut g, P, GATES[9].0, Battlefield);
        let mut recipe = CopyRecipe::new(g.object_view(gate).card);
        recipe.overrides = Some(CopyOverrides {
            name: Some(name),
            ..CopyOverrides::NONE
        });
        g.set_copy_recipe(g.object_ref(gate), recipe);
        assert_eq!(g.object_view(gate).name(), name);
        assert!(g.object_view(gate).has_subtype("Gate"));
    }
    let tenth = put(&mut g, P, GATES[9].0, Library);
    activate_maze(&mut g, maze);
    passes(&mut g);
    let mut miss = g.clone();
    finish_search(&mut miss, None);
    assert_eq!(miss.outcome(), None);
    branch(&mut g, Action::ChooseSearch { card: tenth });
    assert_eq!(g.outcome(), None);
    finish_search(&mut g, Some(tenth));
    assert!(g.on_battlefield(tenth) && g.object_view(tenth).tapped);
    assert_eq!(g.outcome(), Some(Outcome::Winner(P)));
    assert_eq!(miss.object_view(tenth).zone, Library);
}

#[test]
fn mazes_end_checks_ten_on_resolution_even_after_an_unsuccessful_search() {
    let mut g = scenario(P);
    let maze = put(&mut g, P, "Maze's End", Battlefield);
    let bounce = put(&mut g, Q, "Boomerang", Hand);
    let gates = GATES.map(|(name, _)| put(&mut g, P, name, Battlefield));
    activate_maze(&mut g, maze);
    assert_eq!(g.outcome(), None);
    let mut answered = g.clone();
    act(&mut answered, Action::Pass);
    cast(&mut answered, bounce, Some(Target::Card(gates[0])));
    passes(&mut answered);
    assert_eq!(answered.object_view(gates[0]).zone, Hand);
    passes(&mut answered);
    finish_search(&mut answered, None);
    assert_eq!(answered.outcome(), None);

    passes(&mut g);
    assert_eq!(g.outcome(), None);
    finish_search(&mut g, None);
    assert_eq!(g.outcome(), Some(Outcome::Winner(P)));
}
