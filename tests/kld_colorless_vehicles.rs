//! Played Kaladesh Vehicle costs, combat triggers, and combat restrictions.
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;

fn ability(card: CardId) -> Action {
    Action::AnnounceActivate {
        card,
        ability: 0,
        counter_payment: Counters::default(),
    }
}

fn crew(game: &mut Game, vehicle: CardId, pilot: CardId) {
    act(game, ability(vehicle));
    let object = game.object_ref(pilot);
    act(game, Action::ChooseCrewer { object });
    act(game, Action::FinishCrew);
    settle(game);
}

fn reach(game: &mut Game, wanted: impl Fn(&Game) -> bool) {
    for _ in 0..64 {
        if wanted(game) {
            return;
        }
        choose(game, |action| {
            matches!(
                action,
                Action::Pass | Action::FinishAttackers | Action::FinishBlockers
            )
        });
    }
    panic!("combat checkpoint was not reached");
}

fn attack(game: &mut Game, attacker: CardId) {
    reach(game, |game| game.state.pending == Pending::Attackers);
    act(game, Action::Attack { card: attacker });
    act(game, Action::FinishAttackers);
}

fn trigger_target(game: &mut Game, recipient: Target) {
    reach(game, |game| {
        matches!(game.state.pending, Pending::Targets { .. })
    });
    act(game, Action::ChooseTarget { target: recipient });
    settle(game);
}

#[test]
fn vehicles_accept_the_printed_crew_minimum_and_use_their_printed_stats() {
    for (name, weak, strong, expected) in [
        ("Ballista Charger", "Grizzly Bears", "Hill Giant", (6, 6)),
        ("Bomat Bazaar Barge", "Grizzly Bears", "Hill Giant", (5, 5)),
        (
            "Demolition Stomper",
            "Serra Angel",
            "Charging Monstrosaur",
            (10, 7),
        ),
        (
            "Fleetwheel Cruiser",
            "Llanowar Elves",
            "Grizzly Bears",
            (5, 3),
        ),
        (
            "Ovalchase Dragster",
            "Ornithopter",
            "Llanowar Elves",
            (6, 1),
        ),
        (
            "Skysovereign, Consul Flagship",
            "Grizzly Bears",
            "Hill Giant",
            (6, 5),
        ),
        ("Smuggler's Copter", "Ornithopter", "Llanowar Elves", (3, 3)),
    ] {
        let mut game = scenario(P);
        let vehicle = put(&mut game, P, name, Zone::Battlefield);
        let insufficient = put(&mut game, P, weak, Zone::Battlefield);
        assert_eq!(game.current_kinds(vehicle) & CREATURE_KIND, 0, "{name}");
        reject(&mut game, ability(vehicle));
        game.tap_objects_as(P, &[insufficient]);
        let pilot = put(&mut game, P, strong, Zone::Battlefield);
        crew(&mut game, vehicle, pilot);
        assert_ne!(game.current_kinds(vehicle) & CREATURE_KIND, 0, "{name}");
        assert!(game.object_view(pilot).tapped, "{name}");
        assert_eq!(stats(&game, vehicle), expected, "{name}");
    }
}

#[test]
fn barge_draws_on_entry_and_chief_boosts_only_other_friendly_artifact_creatures() {
    let mut game = scenario(P);
    let chief = put(&mut game, P, "Chief of the Foundry", Zone::Battlefield);
    let friendly = put(&mut game, P, "Ornithopter", Zone::Battlefield);
    let opposing = put(&mut game, Q, "Ornithopter", Zone::Battlefield);
    let ordinary = put(&mut game, P, "Hill Giant", Zone::Battlefield);
    let barge = put(&mut game, P, "Bomat Bazaar Barge", Zone::Hand);
    let drawn = put(&mut game, P, "Mountain", Zone::Library);
    cast(&mut game, barge, None);
    settle(&mut game);
    assert_eq!(game.object_view(drawn).zone, Zone::Hand);
    assert_eq!(game.current_kinds(barge) & CREATURE_KIND, 0);
    assert_eq!(stats(&game, chief), (2, 3));
    assert_eq!(stats(&game, friendly), (1, 3));
    assert_eq!(stats(&game, opposing), (0, 2));
    assert_eq!(stats(&game, ordinary), (3, 3));
    crew(&mut game, barge, ordinary);
    assert_eq!(stats(&game, barge), (6, 6));
}

#[test]
fn ballista_damages_its_target_when_attacking_and_stomper_rejects_a_two_power_blocker() {
    let mut game = scenario(P);
    let charger = put(&mut game, P, "Ballista Charger", Zone::Battlefield);
    let pilot = put(&mut game, P, "Hill Giant", Zone::Battlefield);
    crew(&mut game, charger, pilot);
    attack(&mut game, charger);
    trigger_target(&mut game, Target::Player(Q));
    assert_eq!(game.state.players[Q.index()].life, 19);

    let mut game = scenario(P);
    let stomper = put(&mut game, P, "Demolition Stomper", Zone::Battlefield);
    let pilot = put(&mut game, P, "Charging Monstrosaur", Zone::Battlefield);
    let two = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    let three = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    crew(&mut game, stomper, pilot);
    attack(&mut game, stomper);
    reach(&mut game, |game| game.state.pending == Pending::Blockers);
    reject(
        &mut game,
        Action::Block {
            blocker: two,
            attacker: stomper,
        },
    );
    act(
        &mut game,
        Action::Block {
            blocker: three,
            attacker: stomper,
        },
    );
}

#[test]
fn fleetwheel_animates_on_entry_and_the_cruiser_and_dragster_keep_haste_and_trample() {
    let mut game = scenario(P);
    let fleetwheel = put(&mut game, P, "Fleetwheel Cruiser", Zone::Hand);
    cast(&mut game, fleetwheel, None);
    settle(&mut game);
    assert_eq!(stats(&game, fleetwheel), (5, 3));
    assert!(
        game.object_view(fleetwheel)
            .keywords
            .contains(Keywords::HASTE.union(Keywords::TRAMPLE))
    );
    let dragster = put(&mut game, P, "Ovalchase Dragster", Zone::Hand);
    let pilot = put(&mut game, P, "Llanowar Elves", Zone::Battlefield);
    cast(&mut game, dragster, None);
    settle(&mut game);
    assert_eq!(game.current_kinds(dragster) & CREATURE_KIND, 0);
    crew(&mut game, dragster, pilot);
    assert!(
        game.object_view(dragster)
            .keywords
            .contains(Keywords::HASTE.union(Keywords::TRAMPLE))
    );
    attack(&mut game, fleetwheel);
    reach(&mut game, |game| {
        game.state.active == Q && game.state.step == Step::Upkeep
    });
    assert_eq!(game.current_kinds(fleetwheel) & CREATURE_KIND, 0);
    assert_eq!(game.current_kinds(dragster) & CREATURE_KIND, 0);
}

#[test]
fn skysovereign_targets_an_opposing_creature_then_an_opposing_planeswalker() {
    let mut game = scenario(P);
    let skysovereign = put(&mut game, P, "Skysovereign, Consul Flagship", Zone::Hand);
    let pilot = put(&mut game, P, "Hill Giant", Zone::Battlefield);
    let bear = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    let walker = put(&mut game, Q, "Gideon of the Trials", Zone::Battlefield);
    game.add_counter(walker, CounterKind::Loyalty, 5);
    cast(&mut game, skysovereign, None);
    reach(&mut game, |game| {
        matches!(game.state.pending, Pending::Targets { .. })
    });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(Q),
        },
    );
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(pilot),
        },
    );
    trigger_target(&mut game, Target::Card(bear));
    assert_eq!(game.object_view(bear).zone, Zone::Graveyard);
    assert_eq!(game.current_kinds(skysovereign) & CREATURE_KIND, 0);
    let entered = game.state.turn;
    reach(&mut game, |game| {
        game.state.turn > entered && game.state.active == P && game.state.step == Step::Main1
    });
    crew(&mut game, skysovereign, pilot);
    assert!(
        game.object_view(skysovereign)
            .keywords
            .contains(Keywords::FLYING)
    );
    let turn = game.state.turn;
    attack(&mut game, skysovereign);
    trigger_target(&mut game, Target::Card(walker));
    assert_eq!(game.state.turn, turn);
    assert_eq!(game.counter_count(walker, CounterKind::Loyalty), 2);
}

#[test]
fn copter_loots_after_attacking_and_offers_a_separate_choice_after_blocking() {
    let mut game = scenario(P);
    let copter = put(&mut game, P, "Smuggler's Copter", Zone::Battlefield);
    let pilot = put(&mut game, P, "Llanowar Elves", Zone::Battlefield);
    let drawn = put(&mut game, P, "Mountain", Zone::Library);
    crew(&mut game, copter, pilot);
    assert!(game.object_view(copter).keywords.contains(Keywords::FLYING));
    attack(&mut game, copter);
    reach(&mut game, |game| {
        game.legal_actions()
            .contains(&Action::ChooseOptional { accept: true })
    });
    act(&mut game, Action::ChooseOptional { accept: true });
    act(&mut game, Action::Discard { card: drawn });
    assert_eq!(game.object_view(drawn).zone, Zone::Graveyard);

    let mut game = scenario(Q);
    let attacker = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    let copter = put(&mut game, P, "Smuggler's Copter", Zone::Battlefield);
    let pilot = put(&mut game, P, "Llanowar Elves", Zone::Battlefield);
    let retained = put(&mut game, P, "Island", Zone::Library);
    act(&mut game, Action::Pass);
    crew(&mut game, copter, pilot);
    attack(&mut game, attacker);
    reach(&mut game, |game| game.state.pending == Pending::Blockers);
    act(
        &mut game,
        Action::Block {
            blocker: copter,
            attacker,
        },
    );
    act(&mut game, Action::FinishBlockers);
    reach(&mut game, |game| {
        game.legal_actions()
            .contains(&Action::ChooseOptional { accept: false })
    });
    act(&mut game, Action::ChooseOptional { accept: false });
    assert_eq!(game.object_view(retained).zone, Zone::Library);
}

#[test]
fn snare_thopter_attacks_when_cast_and_flies_over_a_grounded_blocker() {
    let mut game = scenario(P);
    let thopter = put(&mut game, P, "Snare Thopter", Zone::Hand);
    let blocker = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    cast(&mut game, thopter, None);
    settle(&mut game);
    assert_eq!(stats(&game, thopter), (3, 2));
    attack(&mut game, thopter);
    reach(&mut game, |game| game.state.pending == Pending::Blockers);
    reject(
        &mut game,
        Action::Block {
            blocker,
            attacker: thopter,
        },
    );
}
