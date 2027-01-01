//! Devotion checks, Elspeth's three abilities and the token characteristics they share.
use crate::{
    flows::{advance, attack, start_step},
    forks::{aim, branch},
    passes,
    support::*,
};
use Player::{P0 as P, P1 as Q};
use Zone::{Battlefield, Exile, Graveyard, Hand};
use rustmage_core::{cards::*, engine::*};

const HELIOD: &str = "Heliod, God of the Sun";
const THASSA: &str = "Thassa, God of the Sea";

pub(super) fn target(card: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(card),
    }
}

pub(super) fn activation(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}

#[track_caller]
pub(super) fn activate(g: &mut Game, card: CardId, mana: Mana) {
    let p = g.actor().unwrap().index();
    g.state.players[p].mana = mana;
    act(g, activation(card, 0));
    pay(g);
    assert_eq!(g.state.players[p].mana, [0; 6]);
}

#[track_caller]
pub(super) fn scry_one(g: &mut Game, p: Player) {
    assert_eq!(g.actor(), Some(p));
    let choice = g.observe(p).library_choice.unwrap();
    assert_eq!(choice.remaining.len(), 1);
    let top = choice.remaining[0].id;
    assert!(!choice.surveil);
    assert!(g.observe(p.other()).library_choice.is_none());
    branch(
        g,
        Action::ArrangeLibrary {
            card: top,
            destination: LibraryDestination::Bottom,
        },
    );
    assert_eq!(g.state.players[p.index()].library.first(), Some(&top));
}

fn soldiers(g: &Game, count: usize) {
    assert_eq!(g.controlled_token_ids(Q).count(), 0);
    assert_eq!(g.controlled_token_ids(P).count(), count);
    for id in g.controlled_token_ids(P) {
        let t = g.object_view(id);
        assert!(t.is_token() && !t.tapped && t.has_subtype("Soldier") && !t.has_subtype("Human"));
        assert_eq!(
            (t.power, t.toughness, t.colors, t.kinds),
            (1, 1, colors::WHITE, CREATURE_KIND)
        );
    }
}

fn loyalty(g: &mut Game, id: CardId, index: u16) {
    act(g, activation(id, index));
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(g);
    }
    act(g, Action::Pass);
    branch(g, Action::Pass);
}

#[test]
fn elspeth_recruits_once_or_destroys_by_live_power_on_both_sides() {
    let mut g = scenario(P);
    let elspeth = put(&mut g, P, "Elspeth, Sun's Champion", Hand);
    g.state.players[0].mana = [2, 0, 0, 0, 0, 4];
    cast(&mut g, elspeth, None);
    settle(&mut g);
    assert_eq!(g.state.players[0].mana, [0; 6]);
    assert!(g.object_view(elspeth).is_legendary() && g.has_subtype(elspeth, "Elspeth"));
    assert_eq!(g.counter_count(elspeth, CounterKind::Loyalty), 4);
    reject(&mut g, activation(elspeth, 2));
    let mut recruit = g.clone();
    loyalty(&mut recruit, elspeth, 0);
    assert_eq!(recruit.counter_count(elspeth, CounterKind::Loyalty), 5);
    soldiers(&recruit, 3);
    reject(&mut recruit, activation(elspeth, 1));

    let mine = put(&mut g, P, "Serra Angel", Battlefield);
    let small = put(&mut g, Q, "Hill Giant", Battlefield);
    let boosted = put(&mut g, Q, "Hill Giant", Battlefield);
    act(&mut g, activation(elspeth, 1));
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(&mut g);
    }
    assert_eq!(g.counter_count(elspeth, CounterKind::Loyalty), 1);
    g.add_counter(boosted, CounterKind::PlusOne, 1);
    settle(&mut g);
    assert!(g.on_battlefield(small));
    for id in [mine, boosted] {
        assert_eq!(g.object_view(id).zone, Graveyard);
    }
}

#[test]
fn elspeth_emblems_stack_and_follow_creature_control_after_she_leaves() {
    let mut g = scenario(P);
    let bear = put(&mut g, P, "Bear Cub", Battlefield);
    let enemy = put(&mut g, Q, "Bear Cub", Battlefield);
    for n in 1..=2 {
        let elspeth = put(&mut g, P, "Elspeth, Sun's Champion", Hand);
        cast(&mut g, elspeth, None);
        settle(&mut g);
        g.add_counter(elspeth, CounterKind::Loyalty, 3);
        loyalty(&mut g, elspeth, 2);
        assert_eq!(g.object_view(elspeth).zone, Graveyard);
        assert_eq!(stats(&g, bear), (2 + n * 2, 2 + n * 2));
        assert!(g.keywords(bear).contains(Keywords::FLYING));
        assert_eq!(stats(&g, enemy), (2, 2));
        assert!(!g.keywords(enemy).contains(Keywords::FLYING));
    }
    let later = put(&mut g, P, "Bear Cub", Battlefield);
    assert_eq!(stats(&g, later), (6, 6));
    assert!(g.keywords(later).contains(Keywords::FLYING));
    g.change_controller(g.object_ref(later), Q);
    assert_eq!(stats(&g, later), (2, 2));
    assert!(!g.keywords(later).contains(Keywords::FLYING));
}

#[test]
fn evangel_counts_current_white_symbols_including_its_own_only_if_still_present() {
    let mut g = scenario(P);
    put(&mut g, P, "Savannah Lions", Battlefield);
    put(&mut g, Q, "Serra Angel", Battlefield);
    let cleric = put(&mut g, P, "Evangel of Heliod", Hand);
    g.state.players[0].mana = [2, 0, 0, 0, 0, 4];
    cast(&mut g, cleric, None);
    passes(&mut g);
    assert_eq!(g.state.players[0].mana, [0; 6]);
    assert_eq!(stats(&g, cleric), (1, 3));
    assert_eq!(g.state.stack.len(), 1);
    let mut removed = g.clone();
    removed.move_object(cleric, Exile);
    settle(&mut removed);
    soldiers(&removed, 1);
    put(&mut g, P, "Serra Angel", Battlefield);
    settle(&mut g);
    soldiers(&g, 5);
}

#[test]
fn the_two_gods_require_five_symbols_of_their_own_color_only_on_the_battlefield() {
    for (name, double, single, wrong, size, mana) in [
        (
            HELIOD,
            "Serra Angel",
            "Savannah Lions",
            "Wind Drake",
            (5, 6),
            [1, 0, 0, 0, 0, 3],
        ),
        (
            THASSA,
            "Sea-Dasher Octopus",
            "Wind Drake",
            "Savannah Lions",
            (5, 5),
            [0, 1, 0, 0, 0, 2],
        ),
    ] {
        let mut g = scenario(Q);
        let god = put(&mut g, Q, name, Hand);
        assert!(g.object_view(god).is_creature());
        g.state.players[1].mana = mana;
        cast(&mut g, god, None);
        assert!(g.object_view(god).is_creature());
        settle(&mut g);
        assert_eq!(g.state.players[1].mana, [0; 6]);
        assert!(g.object_view(god).is_legendary());
        put(&mut g, P, double, Battlefield);
        put(&mut g, Q, double, Battlefield);
        put(&mut g, Q, single, Battlefield);
        put(&mut g, Q, wrong, Battlefield);
        assert_eq!(g.object_view(god).kinds, ENCHANTMENT_KIND);
        assert!(!g.object_view(god).has_subtype("God"));
        assert!(g.keywords(god).contains(Keywords::INDESTRUCTIBLE));
        let fifth = put(&mut g, Q, single, Battlefield);
        assert_eq!(g.object_view(god).kinds, ENCHANTMENT_KIND | CREATURE_KIND);
        assert!(g.object_view(god).has_subtype("God"));
        assert_eq!(stats(&g, god), size);
        assert!(g.keywords(god).contains(Keywords::INDESTRUCTIBLE));
        assert!(!g.keywords(god).contains(Keywords::VIGILANCE));
        assert_eq!(
            g.keywords(fifth).contains(Keywords::VIGILANCE),
            name == HELIOD
        );
        g.change_controller(g.object_ref(fifth), P);
        assert_eq!(g.object_view(god).kinds, ENCHANTMENT_KIND);
        assert!(!g.keywords(fifth).contains(Keywords::VIGILANCE));
    }
}

#[test]
fn heliods_cleric_is_an_enchantment_with_vigilance_but_no_devotion() {
    let mut g = scenario(P);
    let god = put(&mut g, P, HELIOD, Battlefield);
    for _ in 0..3 {
        put(&mut g, P, "Savannah Lions", Battlefield);
    }
    activate(&mut g, god, [2, 0, 0, 0, 0, 2]);
    settle(&mut g);
    assert_eq!(g.controlled_token_ids(P).count(), 1);
    let cleric = g.controlled_token_ids(P).next().unwrap();
    let t = g.object_view(cleric);
    assert!(t.is_token() && !t.tapped && t.has_subtype("Cleric"));
    assert_eq!(
        (t.power, t.toughness, t.colors, t.kinds),
        (2, 1, colors::WHITE, ENCHANTMENT_KIND | CREATURE_KIND)
    );
    assert!(!g.is_creature(god));
    assert!(g.keywords(cleric).contains(Keywords::VIGILANCE));
    g.move_object(god, Exile);
    assert!(!g.keywords(cleric).contains(Keywords::VIGILANCE));
}

#[test]
fn master_protects_itself_and_sustains_only_its_controllers_elementals() {
    let mut g = scenario(P);
    let own = put(&mut g, P, "Vaporkin", Battlefield);
    let enemy = put(&mut g, Q, "Vaporkin", Battlefield);
    let master = put(&mut g, P, "Master of Waves", Hand);
    g.state.players[0].mana = [0, 1, 0, 0, 0, 3];
    cast(&mut g, master, None);
    passes(&mut g);
    assert_eq!(g.state.players[0].mana, [0; 6]);
    assert_eq!(stats(&g, master), (2, 1));
    assert_eq!(stats(&g, own), (3, 2));
    assert_eq!(stats(&g, enemy), (2, 1));
    let mut missing = g.clone();
    missing.move_object(master, Exile);
    settle(&mut missing);
    assert_eq!(missing.controlled_token_ids(P).count(), 0);
    put(&mut g, P, "Sea-Dasher Octopus", Battlefield);
    settle(&mut g);
    let tokens: Vec<_> = g.controlled_token_ids(P).collect();
    assert_eq!(tokens.len(), 4);
    for &id in &tokens {
        let t = g.object_view(id);
        assert!(t.is_token() && t.has_subtype("Elemental") && !t.tapped);
        assert_eq!(
            (t.power, t.toughness, t.colors, t.kinds),
            (2, 1, colors::BLUE, CREATURE_KIND)
        );
    }
    act(&mut g, Action::Pass);
    let shock = put(&mut g, Q, "Shock", Hand);
    act(&mut g, Action::AnnounceCast { card: shock });
    reject(&mut g, target(master));
    aim(&mut g, Target::Card(own));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(own).zone, Graveyard);
    g.change_controller(g.object_ref(master), Q);
    assert_eq!(stats(&g, enemy), (3, 2));
    for &id in &tokens {
        assert_eq!(stats(&g, id), (1, 0));
    }
    g.state_based_actions();
    assert!(tokens.into_iter().all(|id| !g.on_battlefield(id)));
}

#[test]
fn thassa_scries_only_on_own_upkeep_and_prevents_new_blocks_below_five() {
    let mut g = scenario(P);
    let god = put(&mut g, P, THASSA, Battlefield);
    let attacker = put(&mut g, P, "Bear Cub", Battlefield);
    let blocker = put(&mut g, Q, "Bear Cub", Battlefield);
    let mut upkeep = g.clone();
    start_step(&mut upkeep, Step::Upkeep);
    passes(&mut upkeep);
    scry_one(&mut upkeep, P);
    start_step(&mut upkeep, Step::End);
    passes(&mut upkeep);
    assert_eq!(upkeep.state.active, Q);
    assert_eq!(upkeep.state.step, Step::Upkeep);
    assert!(upkeep.state.stack.is_empty());

    let mut blocked = g.clone();
    attack(&mut blocked, attacker);
    advance(&mut blocked, |g| g.state.pending == Pending::Blockers);
    let block = Action::Block { attacker, blocker };
    act(&mut blocked, block.clone());
    act(&mut blocked, Action::FinishBlockers);
    for game in [&mut g, &mut blocked] {
        game.state.players[0].mana = [0, 1, 0, 0, 0, 1];
        act(game, activation(god, 0));
        reject(game, target(blocker));
        aim(game, Target::Card(attacker));
        pay(game);
        assert_eq!(game.state.players[0].mana, [0; 6]);
        settle(game);
    }
    assert!(blocked.state.blocks.contains(&(blocker, attacker)));
    attack(&mut g, attacker);
    advance(&mut g, |g| g.state.pending == Pending::Blockers);
    reject(&mut g, block);
}

#[test]
fn creatures_require_their_printed_colors_and_enter_with_the_expected_bodies() {
    for (name, mana, size, subtypes) in [
        ("Decorated Griffin", [1, 0, 0, 0, 0, 4], (2, 3), "Griffin"),
        (
            "Evangel of Heliod",
            [2, 0, 0, 0, 0, 4],
            (1, 3),
            "Human Cleric",
        ),
        ("Fabled Hero", [2, 0, 0, 0, 0, 1], (2, 2), "Human Soldier"),
        (
            "Favored Hoplite",
            [1, 0, 0, 0, 0, 0],
            (1, 2),
            "Human Soldier",
        ),
        ("Hundred-Handed One", [2, 0, 0, 0, 0, 2], (3, 5), "Giant"),
        (
            "Phalanx Leader",
            [2, 0, 0, 0, 0, 0],
            (1, 1),
            "Human Soldier",
        ),
        (
            "Soldier of the Pantheon",
            [1, 0, 0, 0, 0, 0],
            (2, 1),
            "Human Soldier",
        ),
        (
            "Artisan of Forms",
            [0, 1, 0, 0, 0, 1],
            (1, 1),
            "Human Wizard",
        ),
        (
            "Master of Waves",
            [0, 1, 0, 0, 0, 3],
            (2, 1),
            "Merfolk Wizard",
        ),
        (
            "Meletis Charlatan",
            [0, 1, 0, 0, 0, 2],
            (2, 3),
            "Human Wizard",
        ),
        ("Prognostic Sphinx", [0, 2, 0, 0, 0, 3], (3, 5), "Sphinx"),
        ("Sealock Monster", [0, 2, 0, 0, 0, 3], (5, 5), "Octopus"),
        ("Shipbreaker Kraken", [0, 2, 0, 0, 0, 4], (6, 6), "Kraken"),
        (
            "Triton Fortune Hunter",
            [0, 1, 0, 0, 0, 2],
            (2, 2),
            "Merfolk Soldier",
        ),
        (
            "Akroan Hoplite",
            [1, 0, 0, 1, 0, 0],
            (1, 2),
            "Human Soldier",
        ),
        (
            "Anax and Cymede",
            [1, 0, 0, 1, 0, 1],
            (3, 2),
            "Human Soldier",
        ),
        (
            "Battlewise Hoplite",
            [1, 1, 0, 0, 0, 0],
            (2, 2),
            "Human Soldier",
        ),
        ("Horizon Chimera", [0, 1, 0, 0, 1, 2], (3, 2), "Chimera"),
    ] {
        let mut g = scenario(P);
        let card = put(&mut g, P, name, Hand);
        for (i, &required) in mana[..5].iter().enumerate() {
            if required > 0 {
                let pool = &mut g.state.players[0].mana;
                *pool = mana;
                pool[i] -= 1;
                pool[5] += 1;
                reject(&mut g, Action::AnnounceCast { card });
            }
        }
        g.state.players[0].mana = mana;
        cast(&mut g, card, None);
        assert_eq!(g.state.players[0].mana, [0; 6], "{name}");
        settle(&mut g);
        let view = g.object_view(card);
        assert_eq!(view.zone, Battlefield, "{name}");
        assert_eq!(view.kinds, CREATURE_KIND, "{name}");
        assert_eq!(view.is_legendary(), name == "Anax and Cymede", "{name}");
        assert_eq!(stats(&g, card), size, "{name}");
        for subtype in subtypes.split_whitespace() {
            assert!(view.has_subtype(subtype), "{name} should be a {subtype}");
        }
    }
}
