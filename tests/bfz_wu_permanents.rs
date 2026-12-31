use crate::support::*;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;

fn passes(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn target(card: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(card),
    }
}

fn activation(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}

fn activate(game: &mut Game, card: CardId, ability: u16) {
    act(game, activation(card, ability));
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
}

#[test]
fn felidar_sovereign_checks_forty_life_at_own_upkeep_and_resolution() {
    let mut game = scenario(P);
    let source = put(&mut game, P, "Felidar Sovereign", Zone::Hand);
    let shock = put(&mut game, Q, "Shock", Zone::Hand);
    cast(&mut game, source, None);
    settle(&mut game);
    assert_eq!(stats(&game, source), (4, 6));
    assert!(
        game.keywords(source)
            .contains(Keywords::VIGILANCE.union(Keywords::LIFELINK))
    );

    for (active, life) in [(P, 39), (Q, 40)] {
        let mut no_trigger = game.clone();
        no_trigger.state.players[P.index()].life = life;
        no_trigger.state.active = active;
        no_trigger.begin_step(Step::Upkeep);
        no_trigger.prepare_triggers();
        assert!(no_trigger.state.stack.is_empty());
    }
    game.state.players[P.index()].life = 40;
    game.begin_step(Step::Upkeep);
    game.prepare_triggers();
    assert_eq!(game.state.stack.len(), 1);
    let mut win = game.clone();
    settle(&mut win);
    assert!(win.outcome().is_some());
    act(&mut game, Action::Pass);
    cast(&mut game, shock, Some(Target::Player(P)));
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].life, 38);
    assert!(game.outcome().is_none());
}

#[test]
fn gideon_animates_with_prevention_and_creates_the_knight_and_emblem() {
    let mut game = scenario(P);
    let gideon = put(&mut game, P, "Gideon, Ally of Zendikar", Zone::Hand);
    let ally = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let enemy = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    cast(&mut game, gideon, None);
    settle(&mut game);
    assert_eq!(game.counter_count(gideon, CounterKind::Loyalty), 4);

    let mut animation = game.clone();
    animation.change_object_form(
        animation.object_ref(gideon),
        AnimationSpec {
            creature_types: AnimationCreatureTypes::Named(&["Dragon"]),
            base: Some((4, 4)),
            ..AnimationSpec::UNTIL_END_OF_TURN
        },
        AnimationTypeMode::AddCreature,
    );
    activate(&mut animation, gideon, 0);
    settle(&mut animation);
    let view = animation.object_view(gideon);
    assert_eq!(view.counters.get(CounterKind::Loyalty), 5);
    assert_eq!(
        view.kinds & (CREATURE_KIND | PLANESWALKER_KIND),
        CREATURE_KIND | PLANESWALKER_KIND
    );
    assert_eq!((view.power, view.toughness), (5, 5));
    assert!(view.has_subtype("Human") && view.has_subtype("Soldier") && view.has_subtype("Ally"));
    assert!(view.has_subtype("Dragon"));
    assert!(view.keywords.contains(Keywords::INDESTRUCTIBLE));
    animation.apply_damage_batch(&[DamageEvent {
        source: animation.damage_source(enemy),
        target: Target::Card(gideon),
        amount: 3,
        preventable: true,
        combat: false,
    }]);
    assert_eq!(animation.object_view(gideon).damage, 0);
    assert_eq!(animation.counter_count(gideon, CounterKind::Loyalty), 5);
    animation.finish_cleanup();
    assert_eq!(animation.object_view(gideon).kinds & CREATURE_KIND, 0);

    let mut tokens = game.clone();
    activate(&mut tokens, gideon, 1);
    settle(&mut tokens);
    let knights: Vec<_> = tokens.controlled_token_ids(P).collect();
    assert_eq!(knights.len(), 1);
    let knight = tokens.object_view(knights[0]);
    assert!(knight.has_subtype("Knight") && knight.has_subtype("Ally"));
    assert_eq!((knight.power, knight.toughness, knight.colors), (2, 2, 1));
    assert_eq!(tokens.counter_count(gideon, CounterKind::Loyalty), 4);

    activate(&mut game, gideon, 2);
    settle(&mut game);
    assert_eq!(game.object_view(gideon).zone, Zone::Graveyard);
    assert!(
        game.observe(P)
            .objects
            .iter()
            .any(|row| row.zone == Zone::Command && row.emblem.is_some())
    );
    assert_eq!(stats(&game, ally), (3, 3));
    assert_eq!(stats(&game, enemy), (3, 3));
    let late = put(&mut game, P, "Bear Cub", Zone::Hand);
    cast(&mut game, late, None);
    settle(&mut game);
    assert_eq!(stats(&game, late), (3, 3));
}

#[test]
fn quarantine_field_targets_its_actual_isolation_count_and_returns_each_exile() {
    let mut game = scenario(P);
    let field = put(&mut game, P, "Quarantine Field", Zone::Hand);
    put(&mut game, P, "Doubling Season", Zone::Battlefield);
    let targets = ["Grizzly Bears", "Short Bow", "Glorious Anthem"]
        .map(|name| put(&mut game, Q, name, Zone::Battlefield));
    let land = put(&mut game, Q, "Island", Zone::Battlefield);
    let remove = put(&mut game, Q, "Naturalize", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: field });
    act(&mut game, Action::ChooseX { value: 1 });
    act(
        &mut game,
        Action::PayCosts {
            payment: [2, 0, 0, 0, 0, 2],
        },
    );
    passes(&mut game);
    assert_eq!(game.counter_count(field, CounterKind::Isolation), 2);
    reject(&mut game, target(land));
    let mut empty = game.clone();
    act(&mut empty, Action::FinishTargets);
    settle(&mut empty);
    assert!(targets.iter().all(|&id| empty.on_battlefield(id)));
    act(&mut game, target(targets[0]));
    act(&mut game, target(targets[1]));
    assert!(!game.legal_actions().contains(&target(targets[2])));
    let mut departed = game.clone();
    act(&mut departed, Action::Pass);
    cast(&mut departed, remove, Some(Target::Card(field)));
    settle(&mut departed);
    assert!(targets.iter().all(|&id| departed.on_battlefield(id)));
    settle(&mut game);
    for id in &targets[..2] {
        assert_eq!(game.object_view(*id).zone, Zone::Exile);
    }
    assert!(game.on_battlefield(targets[2]));
    act(&mut game, Action::Pass);
    cast(&mut game, remove, Some(Target::Card(field)));
    settle(&mut game);
    assert!(targets.iter().all(|&id| game.on_battlefield(id)));
}

#[test]
fn serene_steward_declares_the_target_before_offering_white_payment() {
    let mut game = scenario(P);
    let steward = put(&mut game, P, "Serene Steward", Zone::Hand);
    let heal = put(&mut game, P, "Revitalize", Zone::Hand);
    let creature = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    let answer = put(&mut game, Q, "Boomerang", Zone::Hand);
    cast(&mut game, steward, None);
    settle(&mut game);
    assert_eq!(stats(&game, steward), (2, 2));
    cast(&mut game, heal, None);
    passes(&mut game);
    act(&mut game, target(creature));
    let mut invalid = game.clone();
    act(&mut invalid, Action::Pass);
    cast(&mut invalid, answer, Some(Target::Card(creature)));
    settle(&mut invalid);
    assert_eq!(invalid.object_view(creature).zone, Zone::Hand);
    passes(&mut game);
    let mut decline = game.clone();
    act(&mut decline, Action::DeclineResolutionMana);
    settle(&mut decline);
    assert_eq!(decline.counter_count(creature, CounterKind::PlusOne), 0);
    act(
        &mut game,
        Action::PayResolutionMana {
            payment: [1, 0, 0, 0, 0, 0],
        },
    );
    settle(&mut game);
    assert_eq!(game.counter_count(creature, CounterKind::PlusOne), 1);
}

#[test]
fn dampening_pulse_tracks_late_entrants_control_changes_and_departure() {
    let mut game = scenario(P);
    let pulse = put(&mut game, P, "Dampening Pulse", Zone::Hand);
    let ally = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let foe = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    cast(&mut game, pulse, None);
    settle(&mut game);
    let late = put(&mut game, Q, "Bear Cub", Zone::Hand);
    game.move_object(late, Zone::Battlefield);
    assert_eq!(stats(&game, ally), (2, 2));
    assert_eq!(stats(&game, foe), (1, 2));
    assert_eq!(stats(&game, late), (1, 2));
    game.change_controller(game.object_ref(ally), Q);
    game.change_controller(game.object_ref(foe), P);
    assert_eq!(stats(&game, ally), (1, 2));
    assert_eq!(stats(&game, foe), (2, 2));
    game.move_object(pulse, Zone::Graveyard);
    assert_eq!(stats(&game, ally), (2, 2));
    assert_eq!(stats(&game, late), (2, 2));
}

#[test]
fn prism_array_spends_crystal_counters_and_all_five_colors_separately() {
    let mut game = scenario(P);
    let prism = put(&mut game, P, "Prism Array", Zone::Hand);
    let noncast = put(&mut game, P, "Prism Array", Zone::Hand);
    let enemy = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    game.move_object(noncast, Zone::Battlefield);
    assert_eq!(game.counter_count(noncast, CounterKind::Crystal), 0);
    act(&mut game, Action::AnnounceCast { card: prism });
    act(
        &mut game,
        Action::PayCosts {
            payment: [1, 2, 0, 1, 0, 1],
        },
    );
    settle(&mut game);
    assert_eq!(game.counter_count(prism, CounterKind::Crystal), 3);
    assert_eq!(game.counter_count(prism, CounterKind::Charge), 0);
    let tap = |card, counter| Action::AnnounceActivate {
        card,
        ability: 0,
        counter_payment: Counters::of(counter, 1),
    };
    reject(&mut game, tap(noncast, CounterKind::Crystal));
    reject(&mut game, tap(prism, CounterKind::Charge));
    act(&mut game, tap(prism, CounterKind::Crystal));
    act(&mut game, target(enemy));
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    settle(&mut game);
    assert_eq!(game.counter_count(prism, CounterKind::Crystal), 2);
    assert!(game.object_view(enemy).tapped);
    act(&mut game, activation(prism, 1));
    act(
        &mut game,
        Action::PayCosts {
            payment: [1, 1, 1, 1, 1, 0],
        },
    );
    passes(&mut game);
    let scry = game.observe(P).library_choice.unwrap();
    assert!(!scry.surveil);
    assert_eq!(scry.remaining.len(), 3);
    assert!(game.observe(Q).library_choice.is_none());
    for card in scry.remaining {
        act(
            &mut game,
            Action::ArrangeLibrary {
                card: card.id,
                destination: LibraryDestination::Top,
            },
        );
    }
    settle(&mut game);
}

#[test]
fn felidar_cub_sacrifices_itself_to_destroy_exactly_an_enchantment() {
    let mut game = scenario(P);
    let cub = put(&mut game, P, "Felidar Cub", Zone::Hand);
    let enchantment = put(&mut game, Q, "Glorious Anthem", Zone::Battlefield);
    let artifact = put(&mut game, Q, "Short Bow", Zone::Battlefield);
    cast(&mut game, cub, None);
    settle(&mut game);
    act(&mut game, activation(cub, 0));
    reject(&mut game, target(artifact));
    act(&mut game, target(enchantment));
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    assert_eq!(game.object_view(cub).zone, Zone::Graveyard);
    assert!(game.on_battlefield(enchantment));
    settle(&mut game);
    assert_eq!(game.object_view(enchantment).zone, Zone::Graveyard);
    assert!(game.on_battlefield(artifact));
}

#[test]
fn stasis_snare_flashes_in_and_exiles_only_until_the_exact_source_leaves() {
    let mut game = scenario(Q);
    let snare = put(&mut game, P, "Stasis Snare", Zone::Hand);
    let own = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let theirs = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    let correction = put(&mut game, Q, "Naturalize", Zone::Hand);
    let diversion = put(&mut game, Q, "Divination", Zone::Hand);
    cast(&mut game, diversion, None);
    act(&mut game, Action::Pass);
    cast(&mut game, snare, None);
    passes(&mut game);
    reject(&mut game, target(own));
    act(&mut game, target(theirs));
    let previous = game.object_ref(theirs);
    let mut before = game.clone();
    if before.actor() != Some(Q) {
        act(&mut before, Action::Pass);
    }
    cast(&mut before, correction, Some(Target::Card(snare)));
    settle(&mut before);
    assert_eq!(before.object_ref(theirs), previous);
    assert!(before.on_battlefield(theirs));

    settle(&mut game);
    assert_eq!(game.object_view(theirs).zone, Zone::Exile);
    if game.actor() != Some(Q) {
        act(&mut game, Action::Pass);
    }
    cast(&mut game, correction, Some(Target::Card(snare)));
    settle(&mut game);
    assert!(game.on_battlefield(theirs));
    assert_ne!(game.object_ref(theirs), previous);
}
