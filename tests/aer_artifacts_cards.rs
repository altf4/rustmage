//! Played checks of Aether Revolt's artifact, land, and factory definitions.
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;
const ENERGY: PlayerCounterKind = PlayerCounterKind::Energy;

fn ability(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}

fn finish_cost(game: &mut Game) {
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
}

fn activate(game: &mut Game, card: CardId, index: u16) {
    act(game, ability(card, index));
    finish_cost(game);
}

fn target(game: &mut Game, target: Target) {
    act(game, Action::ChooseTarget { target });
}

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn progress(game: &mut Game) {
    match &game.state.pending {
        Pending::Priority => act(game, Action::Pass),
        Pending::Attackers => act(game, Action::FinishAttackers),
        Pending::Blockers => act(game, Action::FinishBlockers),
        Pending::Damage => {
            let range = game.damage_assignment_range().unwrap();
            act(
                game,
                Action::AssignDamage {
                    target: range.target,
                    amount: range.maximum,
                },
            );
        }
        Pending::OrderTriggers { .. } => {
            choose(game, |action| matches!(action, Action::PutTrigger { .. }))
        }
        other => panic!("expected a combat or trigger continuation, found {other:?}"),
    }
}

fn reach(game: &mut Game, checkpoint: impl Fn(&Game) -> bool) {
    for _ in 0..96 {
        if checkpoint(game) {
            return;
        }
        progress(game);
    }
    panic!("expected checkpoint was not reached");
}

fn resolve(game: &mut Game) {
    reach(game, |game| {
        game.state.stack.is_empty()
            && game.state.resolving.is_none()
            && game.state.pending == Pending::Priority
    });
}

fn energy(game: &Game, player: Player) -> u64 {
    game.state.players[player.index()].player_counter(ENERGY)
}

fn crew(game: &mut Game, vehicle: CardId, index: u16, crewers: &[CardId]) {
    act(game, ability(vehicle, index));
    for &contributor in crewers {
        let object = game.object_ref(contributor);
        act(game, Action::ChooseCrewer { object });
    }
    act(game, Action::FinishCrew);
    resolve(game);
}

#[test]
fn artifact_factories_produce_the_exact_objects_and_combat_animation() {
    let mut game = scenario(P);
    let gremlin = spawn(&mut game, P, Card(17718), Zone::Battlefield);
    let ragavan = spawn(&mut game, P, Card(17719), Zone::Battlefield);
    let cell = spawn(&mut game, P, Card(17720), Zone::Battlefield);
    let artifact = put(&mut game, P, "Mind Stone", Zone::Battlefield);
    let opposing = put(&mut game, Q, "Mind Stone", Zone::Battlefield);
    assert_eq!(stats(&game, gremlin), (2, 2));
    assert_eq!(game.object_view(gremlin).colors, 8);
    assert!(game.has_subtype(gremlin, "Gremlin"));
    assert_eq!(stats(&game, ragavan), (2, 1));
    assert_eq!(game.object_view(ragavan).name(), "Ragavan");
    assert!(game.object_view(ragavan).is_legendary());
    assert!(game.has_subtype(ragavan, "Monkey"));
    assert_eq!(game.object_view(cell).kinds, 16);
    assert!(!game.has_subtype(cell, "Treasure"));
    choose(
        &mut game,
        |action| matches!(action, Action::ActivateMana { card, production, .. } if *card == cell && *production == [0, 1, 0, 0, 0, 0]),
    );
    assert!(!game.on_battlefield(cell));
    assert_eq!(game.state.players[P.index()].mana[1], 9);
    game.create_emblem(P, Card(17721));
    reach(&mut game, |game| {
        matches!(game.state.pending, Pending::Targets { .. })
    });
    assert_eq!(game.state.step, Step::BeginCombat);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(opposing),
        },
    );
    target(&mut game, Target::Card(artifact));
    resolve(&mut game);
    assert_eq!(stats(&game, artifact), (5, 5));
    assert_eq!(game.object_view(artifact).kinds & 17, 17);
    let next_turn = game.state.turn + 1;
    reach(&mut game, |game| {
        game.state.turn == next_turn && game.state.step == Step::BeginCombat
    });
    assert_eq!(stats(&game, artifact), (5, 5));
    assert_eq!(game.state.pending, Pending::Priority);
}

#[test]
fn harvester_turret_and_walker_commit_exact_energy_and_life_payments() {
    let mut game = scenario(P);
    let harvester = put(&mut game, P, "Aethersphere Harvester", Zone::Hand);
    let turret = put(&mut game, P, "Consulate Turret", Zone::Battlefield);
    let crewer = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let reservoir = put(&mut game, P, "Reservoir Walker", Zone::Hand);
    cast(&mut game, harvester, None);
    resolve(&mut game);
    assert_eq!(energy(&game, P), 2);
    reject(&mut game, ability(turret, 1));
    activate(&mut game, turret, 0);
    assert_eq!(energy(&game, P), 2);
    resolve(&mut game);
    assert_eq!(energy(&game, P), 3);
    crew(&mut game, harvester, 1, &[crewer]);
    assert_eq!(stats(&game, harvester), (3, 5));
    assert!(
        game.object_view(harvester)
            .keywords
            .contains(Keywords::FLYING)
    );
    activate(&mut game, harvester, 0);
    resolve(&mut game);
    assert!(
        game.object_view(harvester)
            .keywords
            .contains(Keywords::LIFELINK)
    );
    assert_eq!(energy(&game, P), 2);
    cast(&mut game, reservoir, None);
    resolve(&mut game);
    assert_eq!(energy(&game, P), 5);
    assert_eq!(game.state.players[P.index()].life, 23);
    game.state.objects[turret as usize].tapped = false;
    act(&mut game, ability(turret, 1));
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(crewer),
        },
    );
    target(&mut game, Target::Player(Q));
    finish_cost(&mut game);
    resolve(&mut game);
    assert_eq!(energy(&game, P), 2);
    assert_eq!(game.state.players[Q.index()].life, 18);
}

#[test]
fn statuary_funds_nonartifacts_and_breaker_improvises_then_must_attack() {
    let mut game = scenario(P);
    put(&mut game, P, "Inspiring Statuary", Zone::Battlefield);
    let helpers: Vec<_> = (0..7)
        .map(|_| put(&mut game, P, "Ornithopter", Zone::Battlefield))
        .collect();
    let giant = put(&mut game, P, "Grizzly Bears", Zone::Hand);
    let ordinary_artifact = put(&mut game, P, "Mind Stone", Zone::Hand);
    let breaker = put(&mut game, P, "Barricade Breaker", Zone::Hand);
    let green = [0, 0, 0, 0, 1, 0];
    game.state.players[P.index()].mana = green;
    reject(
        &mut game,
        Action::AnnounceCast {
            card: ordinary_artifact,
        },
    );
    act(&mut game, Action::AnnounceCast { card: giant });
    act(&mut game, Action::BeginImprovise);
    let object = game.object_ref(helpers[0]);
    act(&mut game, Action::ChooseImproviser { object });
    act(&mut game, Action::PayCosts { payment: green });
    resolve(&mut game);
    act(&mut game, Action::AnnounceCast { card: breaker });
    act(&mut game, Action::BeginImprovise);
    for helper in &helpers[1..] {
        let object = game.object_ref(*helper);
        act(&mut game, Action::ChooseImproviser { object });
    }
    let statuary = game
        .state
        .objects
        .iter()
        .position(|row| row.card.name() == "Inspiring Statuary")
        .unwrap() as CardId;
    let object = game.object_ref(statuary);
    act(&mut game, Action::ChooseImproviser { object });
    pay(&mut game);
    resolve(&mut game);
    assert_eq!(stats(&game, breaker), (7, 5));
    assert!(
        helpers
            .iter()
            .all(|&helper| game.object_view(helper).tapped)
    );
    game.state.objects[breaker as usize].summoning_sick = false;
    reach(&mut game, |game| game.state.pending == Pending::Attackers);
    assert!(!game.legal_actions().contains(&Action::FinishAttackers));
    act(&mut game, Action::Attack { card: breaker });
    act(&mut game, Action::FinishAttackers);
}

#[test]
fn assembler_copies_an_opponents_artifact_with_noncopiable_haste_and_exact_exile() {
    let mut game = scenario(P);
    let assembler = put(&mut game, P, "Cogwork Assembler", Zone::Battlefield);
    let subject = put(&mut game, Q, "Ornithopter", Zone::Battlefield);
    act(&mut game, ability(assembler, 0));
    target(&mut game, Target::Card(subject));
    finish_cost(&mut game);
    resolve(&mut game);
    let token = game.controlled_token_ids(P).next().unwrap();
    assert_eq!(game.object_view(token).name(), "Ornithopter");
    assert!(game.object_view(token).keywords.contains(Keywords::HASTE));
    assert!(
        !game
            .copiable_recipe(game.object_ref(token))
            .definition
            .keywords()
            .contains(Keywords::HASTE)
    );
    reach(&mut game, |game| {
        game.state.step == Step::End && !game.on_battlefield(token)
    });
    assert!(game.on_battlefield(subject));
}

#[test]
fn crackdown_and_array_track_nonmana_activations_and_spire_keeps_its_colored_guard() {
    let mut game = scenario(P);
    let construct = put(&mut game, P, "Crackdown Construct", Zone::Battlefield);
    let array = put(&mut game, P, "Pacification Array", Zone::Battlefield);
    let spire = put(&mut game, P, "Spire of Industry", Zone::Battlefield);
    let artifact = put(&mut game, Q, "Ornithopter", Zone::Battlefield);
    let creature = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    let land = put(&mut game, Q, "Forest", Zone::Battlefield);
    let color = [0, 0, 0, 1, 0, 0];
    let pay_life = Action::ActivateMana {
        card: spire,
        ability: 1,
        payment: [0; 6],
        counter_payment: Counters::default(),
        production: color,
    };
    let mut no_artifact = game.clone();
    no_artifact.move_object(array, Zone::Graveyard);
    no_artifact.move_object(construct, Zone::Graveyard);
    reject(&mut no_artifact, pay_life.clone());
    choose(
        &mut no_artifact,
        |action| matches!(action, Action::ActivateMana { card, ability: 0, production, .. } if *card == spire && *production == [0,0,0,0,0,1]),
    );
    act(&mut game, pay_life);
    assert_eq!(game.state.players[P.index()].life, 19);
    assert_eq!(stats(&game, construct), (2, 2));
    act(&mut game, ability(array, 0));
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(land),
        },
    );
    let mut alternative = game.clone();
    target(&mut alternative, Target::Card(artifact));
    finish_cost(&mut alternative);
    resolve(&mut alternative);
    assert!(alternative.object_view(artifact).tapped);
    target(&mut game, Target::Card(creature));
    finish_cost(&mut game);
    resolve(&mut game);
    assert!(game.object_view(creature).tapped);
    assert_eq!(stats(&game, construct), (3, 3));
    assert!(!game.object_view(land).tapped);
}

#[test]
fn heart_uses_loyalty_and_dreadnought_and_colossus_apply_exact_vehicle_costs() {
    let mut game = scenario(P);
    let heart = put(&mut game, P, "Heart of Kiran", Zone::Battlefield);
    let dreadnought = put(&mut game, P, "Consulate Dreadnought", Zone::Battlefield);
    let colossus = put(&mut game, P, "Peacewalker Colossus", Zone::Battlefield);
    let away = put(&mut game, Q, "Consulate Dreadnought", Zone::Battlefield);
    let walker = put(&mut game, P, "Gideon of the Trials", Zone::Battlefield);
    let first = put(&mut game, P, "Hill Giant", Zone::Battlefield);
    let second = put(&mut game, P, "Hill Giant", Zone::Battlefield);
    game.add_counter(walker, CounterKind::Loyalty, 3);
    act(&mut game, ability(heart, 0));
    let object = game.object_ref(walker);
    act(&mut game, Action::ChooseAdditionalCost { object });
    assert_eq!(game.object_view(walker).counters.loyalty, 2);
    assert!(!game.object_view(first).tapped);
    resolve(&mut game);
    assert_eq!(stats(&game, heart), (4, 4));
    assert!(
        game.object_view(heart)
            .keywords
            .contains(Keywords::FLYING.union(Keywords::VIGILANCE))
    );
    act(&mut game, ability(colossus, 0));
    for invalid in [colossus, away, first] {
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(invalid),
            },
        );
    }
    target(&mut game, Target::Card(dreadnought));
    finish_cost(&mut game);
    resolve(&mut game);
    assert_eq!(stats(&game, dreadnought), (7, 11));
    crew(&mut game, colossus, 1, &[heart]);
    assert_eq!(stats(&game, colossus), (6, 6));
    act(&mut game, ability(dreadnought, 0));
    let object = game.object_ref(first);
    act(&mut game, Action::ChooseCrewer { object });
    reject(&mut game, Action::FinishCrew);
    let object = game.object_ref(second);
    act(&mut game, Action::ChooseCrewer { object });
    act(&mut game, Action::FinishCrew);
    resolve(&mut game);
    assert!(game.object_view(first).tapped && game.object_view(second).tapped);
}

#[test]
fn dragster_draws_and_express_grows_after_actual_attack_declarations() {
    let mut game = scenario(P);
    let dragster = put(&mut game, P, "Daredevil Dragster", Zone::Battlefield);
    let express = put(&mut game, P, "Untethered Express", Zone::Battlefield);
    let a = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let b = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    game.add_counter(dragster, CounterKind::Velocity, 1);
    crew(&mut game, dragster, 0, &[a]);
    crew(&mut game, express, 0, &[b]);
    reach(&mut game, |game| game.state.pending == Pending::Attackers);
    act(&mut game, Action::Attack { card: dragster });
    act(&mut game, Action::Attack { card: express });
    act(&mut game, Action::FinishAttackers);
    reach(&mut game, |game| game.state.step == Step::Main2);
    assert_eq!(game.object_view(dragster).zone, Zone::Graveyard);
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 2);
    assert_eq!(game.object_view(express).counters.plus_one, 1);
    assert!(
        game.object_view(express)
            .keywords
            .contains(Keywords::TRAMPLE)
    );
}

#[test]
fn gontis_heart_counts_own_artifact_entries_and_spends_eight_to_take_an_extra_turn() {
    let mut game = scenario(P);
    let heart = put(&mut game, P, "Gonti's Aether Heart", Zone::Hand);
    let schematic = put(&mut game, P, "Servo Schematic", Zone::Hand);
    let reservoir = put(&mut game, P, "Reservoir Walker", Zone::Hand);
    cast(&mut game, heart, None);
    resolve(&mut game);
    assert_eq!(energy(&game, P), 2);
    reject(&mut game, ability(heart, 0));
    cast(&mut game, schematic, None);
    resolve(&mut game);
    assert_eq!(energy(&game, P), 6);
    cast(&mut game, reservoir, None);
    resolve(&mut game);
    assert_eq!(energy(&game, P), 11);
    activate(&mut game, heart, 0);
    assert_eq!(game.object_view(heart).zone, Zone::Exile);
    assert_eq!(energy(&game, P), 3);
    resolve(&mut game);
    let next_turn = game.state.turn + 1;
    reach(&mut game, |game| {
        game.state.turn == next_turn && game.state.step == Step::Main1
    });
    assert_eq!(game.state.active, P);
}

#[test]
fn hope_can_lock_only_the_exact_player_it_hit_until_its_controllers_turn() {
    let mut game = scenario(P);
    let hope = put(&mut game, P, "Hope of Ghirapur", Zone::Battlefield);
    let spell = put(&mut game, Q, "Opt", Zone::Hand);
    let creature = put(&mut game, Q, "Liberator, Urza's Battlethopter", Zone::Hand);
    reject(&mut game, ability(hope, 0));
    reach(&mut game, |game| game.state.pending == Pending::Attackers);
    act(&mut game, Action::Attack { card: hope });
    act(&mut game, Action::FinishAttackers);
    reach(&mut game, |game| {
        game.state.players[Q.index()].life == 19
            && game.state.pending == Pending::Priority
            && game.actor() == Some(P)
    });
    act(&mut game, ability(hope, 0));
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(P),
        },
    );
    target(&mut game, Target::Player(Q));
    finish_cost(&mut game);
    assert_eq!(game.object_view(hope).zone, Zone::Graveyard);
    resolve(&mut game);
    act(&mut game, Action::Pass);
    game.state.players[Q.index()].mana = [0, 3, 0, 0, 0, 0];
    reject(&mut game, Action::AnnounceCast { card: spell });
    let mut flashed = game.clone();
    cast(&mut flashed, creature, None);
    resolve(&mut flashed);
    assert!(flashed.on_battlefield(creature));
    let old_turn = game.state.turn;
    reach(&mut game, |game| {
        game.state.turn > old_turn && game.state.active == P
    });
    reach(&mut game, |game| {
        game.state.pending == Pending::Priority && game.actor() == Some(Q)
    });
    game.state.players[Q.index()].mana = [0, 1, 0, 0, 0, 0];
    assert!(
        game.legal_actions()
            .contains(&Action::AnnounceCast { card: spell })
    );
}

#[test]
fn bestiary_scries_then_draws_only_for_a_paid_creature_cast_trigger() {
    let mut game = scenario(P);
    put(&mut game, P, "Lifecrafter's Bestiary", Zone::Battlefield);
    let creature = put(&mut game, P, "Grizzly Bears", Zone::Hand);
    let unknown = put(&mut game, P, "Forest", Zone::Library);
    game.begin_step(Step::Upkeep);
    game.prepare_triggers();
    pass_pair(&mut game);
    let bottom = Action::ArrangeLibrary {
        card: unknown,
        destination: LibraryDestination::Bottom,
    };
    assert!(game.legal_actions().contains(&bottom));
    assert!(game.observe(Q).library_choice.is_none());
    act(&mut game, bottom);
    resolve(&mut game);
    assert_eq!(game.state.players[P.index()].library[0], unknown);
    game.state.step = Step::Main1;
    game.state.players[P.index()].mana = [0, 0, 0, 0, 3, 0];
    cast(&mut game, creature, None);
    pass_pair(&mut game);
    let mut declined = game.clone();
    act(&mut declined, Action::DeclineResolutionMana);
    resolve(&mut declined);
    assert_eq!(declined.state.players[P.index()].cards_drawn_this_turn, 0);
    act(
        &mut game,
        Action::PayResolutionMana {
            payment: [0, 0, 0, 0, 1, 0],
        },
    );
    resolve(&mut game);
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 1);
    assert!(game.on_battlefield(creature));
}

#[test]
fn dockhand_uses_only_other_untapped_artifacts_and_keeps_its_library_look_private() {
    let mut game = scenario(P);
    let dockhand = put(&mut game, P, "Merchant's Dockhand", Zone::Battlefield);
    let a = put(&mut game, P, "Ornithopter", Zone::Battlefield);
    let b = put(&mut game, P, "Mind Stone", Zone::Battlefield);
    let foreign = put(&mut game, Q, "Ornithopter", Zone::Battlefield);
    let bottom = put(&mut game, P, "Opt", Zone::Library);
    let hand = put(&mut game, P, "Forest", Zone::Library);
    act(&mut game, ability(dockhand, 0));
    reject(&mut game, Action::ChooseX { value: 3 });
    act(&mut game, Action::ChooseX { value: 2 });
    finish_cost(&mut game);
    choose(&mut game, |action| {
        matches!(action, Action::ChooseCastCost { .. })
    });
    for invalid in [dockhand, foreign] {
        let object = game.object_ref(invalid);
        reject(&mut game, Action::ChooseAdditionalCost { object });
    }
    for artifact in [a, b] {
        let object = game.object_ref(artifact);
        act(&mut game, Action::ChooseAdditionalCost { object });
    }
    assert!(
        [dockhand, a, b]
            .iter()
            .all(|&artifact| game.object_view(artifact).tapped)
    );
    pass_pair(&mut game);
    assert!(game.observe(Q).library_selection.is_none());
    act(&mut game, Action::SelectLibrary { card: hand });
    act(&mut game, Action::FinishLibrarySelection);
    if matches!(game.state.pending, Pending::EffectLibrarySelection { .. }) {
        act(&mut game, Action::OrderLibraryBottom { card: bottom });
    }
    resolve(&mut game);
    assert_eq!(game.object_view(hand).zone, Zone::Hand);
    assert_eq!(game.state.players[P.index()].library[0], bottom);
}

#[test]
fn mimic_names_a_type_and_bonuses_only_other_matching_entrants() {
    let mut game = scenario(P);
    let mimic = put(&mut game, P, "Metallic Mimic", Zone::Hand);
    let peer = put(&mut game, P, "Grizzly Bears", Zone::Hand);
    let other = put(&mut game, P, "Hill Giant", Zone::Hand);
    cast(&mut game, mimic, None);
    pass_pair(&mut game);
    act(
        &mut game,
        Action::ChooseEntryValue {
            value: EntryChoiceValue::CreatureType(CreatureType::printed("Bear")),
        },
    );
    resolve(&mut game);
    assert!(game.has_subtype(mimic, "Bear") && game.has_subtype(mimic, "Shapeshifter"));
    assert_eq!(game.object_view(mimic).counters.plus_one, 0);
    cast(&mut game, peer, None);
    resolve(&mut game);
    assert_eq!(stats(&game, peer), (3, 3));
    cast(&mut game, other, None);
    resolve(&mut game);
    assert_eq!(game.object_view(other).counters.plus_one, 0);
}

#[test]
fn paradox_untaps_only_friendly_nonlands_and_bridge_searches_directly_to_battlefield() {
    let mut game = scenario(P);
    let engine = put(&mut game, P, "Paradox Engine", Zone::Battlefield);
    let bridge = put(&mut game, P, "Planar Bridge", Zone::Battlefield);
    let land = put(&mut game, P, "Forest", Zone::Battlefield);
    let theirs = put(&mut game, Q, "Mind Stone", Zone::Battlefield);
    let spell = put(&mut game, P, "Grizzly Bears", Zone::Hand);
    let nonpermanent = put(&mut game, P, "Opt", Zone::Library);
    let permanent = put(&mut game, P, "Island", Zone::Library);
    for card in [engine, land, theirs] {
        game.state.objects[card as usize].tapped = true;
    }
    activate(&mut game, bridge, 0);
    pass_pair(&mut game);
    assert!(game.observe(Q).search_choice.is_none());
    reject(&mut game, Action::ChooseSearch { card: nonpermanent });
    act(&mut game, Action::ChooseSearch { card: permanent });
    if game.legal_actions().contains(&Action::FinishSearch) {
        act(&mut game, Action::FinishSearch);
    }
    resolve(&mut game);
    assert!(game.on_battlefield(permanent));
    assert!(game.object_view(bridge).tapped);
    cast(&mut game, spell, None);
    pass_pair(&mut game);
    assert!(!game.object_view(engine).tapped && !game.object_view(bridge).tapped);
    assert!(game.object_view(land).tapped && game.object_view(theirs).tapped);
    resolve(&mut game);
}

#[test]
fn schematic_and_trawler_follow_the_actual_graveyard_arrival_and_strict_mana_value() {
    let mut game = scenario(P);
    let trawler = put(&mut game, P, "Scrap Trawler", Zone::Battlefield);
    let schematic = put(&mut game, P, "Servo Schematic", Zone::Hand);
    let lighter = put(&mut game, P, "Ornithopter", Zone::Graveyard);
    let equal = put(&mut game, P, "Mind Stone", Zone::Graveyard);
    let other = put(&mut game, Q, "Ornithopter", Zone::Graveyard);
    let removal = put(&mut game, P, "Disenchant", Zone::Hand);
    cast(&mut game, schematic, None);
    resolve(&mut game);
    assert_eq!(game.controlled_token_ids(P).count(), 1);
    cast(&mut game, removal, Some(Target::Card(schematic)));
    reach(&mut game, |game| {
        matches!(game.state.pending, Pending::Targets { .. })
    });
    for invalid in [equal, other, schematic] {
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(invalid),
            },
        );
    }
    target(&mut game, Target::Card(lighter));
    resolve(&mut game);
    assert_eq!(game.object_view(lighter).zone, Zone::Hand);
    assert_eq!(game.controlled_token_ids(P).count(), 2);
    assert!(game.on_battlefield(trawler));
}

#[test]
fn simulacrum_checks_a_controlled_tezzeret_planeswalker_at_resolution() {
    let mut game = scenario(P);
    let simulacrum = put(&mut game, P, "Tezzeret's Simulacrum", Zone::Battlefield);
    let opposing = put(&mut game, Q, "Tezzeret, Master of Metal", Zone::Battlefield);
    let walker = put(&mut game, P, "Gideon of the Trials", Zone::Battlefield);
    let friendly = put(
        &mut game,
        P,
        "Tezzeret, Betrayer of Flesh",
        Zone::Battlefield,
    );
    for card in [walker, opposing, friendly] {
        game.add_counter(card, CounterKind::Loyalty, 3);
    }
    act(&mut game, ability(simulacrum, 0));
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(P),
        },
    );
    target(&mut game, Target::Player(Q));
    finish_cost(&mut game);
    let mut weaker = game.clone();
    let reference = weaker.object_ref(friendly);
    weaker.change_controller(reference, Q);
    resolve(&mut weaker);
    resolve(&mut game);
    assert_eq!(weaker.state.players[Q.index()].life, 19);
    assert_eq!(game.state.players[Q.index()].life, 17);
}

#[test]
fn treasure_keeper_reveals_past_land_and_expensive_cards_and_may_cast_the_first_match() {
    let mut game = scenario(P);
    let keeper = put(&mut game, P, "Treasure Keeper", Zone::Battlefield);
    let removal = put(&mut game, P, "Disenchant", Zone::Hand);
    let untouched = put(&mut game, P, "Grizzly Bears", Zone::Library);
    let match_card = put(&mut game, P, "Opt", Zone::Library);
    let expensive = put(&mut game, P, "Planar Bridge", Zone::Library);
    let land = put(&mut game, P, "Forest", Zone::Library);
    cast(&mut game, removal, Some(Target::Card(keeper)));
    reach(&mut game, |game| {
        matches!(game.state.pending, Pending::ResolutionCasts { .. })
    });
    let object = game.object_ref(match_card);
    assert!(
        game.legal_actions()
            .contains(&Action::CastRevealedDuringResolution {
                object,
                face: CastFace::Normal
            })
    );
    act(&mut game, Action::FinishResolutionCasts);
    resolve(&mut game);
    let library = &game.state.players[P.index()].library;
    let mut bottom = library[..3].to_vec();
    bottom.sort_unstable();
    assert_eq!(bottom, [match_card, expensive, land]);
    assert_eq!(library.last(), Some(&untouched));
}

#[test]
fn ballista_pays_double_x_and_its_last_counter_can_deal_damage_after_it_dies() {
    let mut game = scenario(P);
    let ballista = put(&mut game, P, "Walking Ballista", Zone::Hand);
    game.state.players[P.index()].mana = [0, 0, 0, 0, 0, 8];
    act(&mut game, Action::AnnounceCast { card: ballista });
    act(&mut game, Action::ChooseX { value: 2 });
    reject(
        &mut game,
        Action::PayCosts {
            payment: [0, 0, 0, 0, 0, 2],
        },
    );
    pay(&mut game);
    resolve(&mut game);
    assert_eq!(stats(&game, ballista), (2, 2));
    assert_eq!(game.state.players[P.index()].mana[5], 4);
    activate(&mut game, ballista, 0);
    resolve(&mut game);
    assert_eq!(stats(&game, ballista), (3, 3));
    for _ in 0..3 {
        act(
            &mut game,
            Action::AnnounceActivate {
                card: ballista,
                ability: 1,
                counter_payment: Counters {
                    plus_one: 1,
                    ..Counters::default()
                },
            },
        );
        target(&mut game, Target::Player(Q));
        finish_cost(&mut game);
        resolve(&mut game);
    }
    assert_eq!(game.object_view(ballista).zone, Zone::Graveyard);
    assert_eq!(game.state.players[Q.index()].life, 17);
}
