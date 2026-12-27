use crate::support::*;
use rustmage_core::{cards::*, engine::*};

fn activate(game: &mut Game, source: CardId, ability: u16, target: Option<Target>) {
    act(
        game,
        Action::AnnounceActivate {
            card: source,
            ability,
            counter_payment: Counters::default(),
        },
    );
    if let Some(target) = target {
        act(game, Action::ChooseTarget { target });
    }
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
}

#[test]
fn automaton_and_guildpact_use_current_controller_and_effective_characteristics() {
    let player = Player::P0;
    let other = player.other();
    let mut game = scenario(player);
    let automaton = put(&mut game, player, "Dovin's Automaton", Zone::Battlefield);
    let glass = put(
        &mut game,
        player,
        "Glass of the Guildpact",
        Zone::Battlefield,
    );
    let ally = put(&mut game, player, "Dreadhorde Butcher", Zone::Battlefield);
    let enemy = put(&mut game, other, "Dreadhorde Butcher", Zone::Battlefield);
    let foreign_dovin = put(
        &mut game,
        other,
        "Dovin, Hand of Control",
        Zone::Battlefield,
    );
    game.add_counter(foreign_dovin, CounterKind::Loyalty, 5);
    assert_eq!(
        game.stats(automaton),
        Stats {
            power: 3,
            toughness: 3
        }
    );
    assert!(!game.keywords(automaton).contains(Keywords::VIGILANCE));
    let dovin = put(
        &mut game,
        player,
        "Dovin, Hand of Control",
        Zone::Battlefield,
    );
    game.add_counter(dovin, CounterKind::Loyalty, 5);
    assert_eq!(
        game.stats(automaton),
        Stats {
            power: 5,
            toughness: 5
        }
    );
    assert!(game.keywords(automaton).contains(Keywords::VIGILANCE));
    assert_eq!(
        game.stats(ally),
        Stats {
            power: 2,
            toughness: 2
        }
    );
    assert_eq!(
        game.stats(enemy),
        Stats {
            power: 1,
            toughness: 1
        }
    );
    game.move_object(dovin, Zone::Graveyard);
    game.move_object(glass, Zone::Graveyard);
    assert_eq!(game.stats(automaton).power, 3);
    assert!(!game.keywords(automaton).contains(Keywords::VIGILANCE));
    assert_eq!(game.stats(ally).power, 1);
}

#[test]
fn plaza_rechecks_two_current_gates_and_reflects_their_actual_mana_types() {
    let player = Player::P0;
    let other = player.other();
    let mut game = scenario(player);
    let gate = put(&mut game, player, "Azorius Guildgate", Zone::Battlefield);
    put(&mut game, player, "Rakdos Guildgate", Zone::Battlefield);
    put(&mut game, other, "Simic Guildgate", Zone::Battlefield);
    let plaza = put(&mut game, player, "Plaza of Harmony", Zone::Hand);
    act(&mut game, Action::PlayLand { card: plaza });
    let mut lost_gate = game.clone();
    lost_gate.move_object(gate, Zone::Graveyard);
    settle(&mut lost_gate);
    assert_eq!(lost_gate.state.players[player.index()].life, 20);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, 23);
    assert!(!game.object_view(plaza).tapped);
    let mut production = game
        .legal_actions()
        .into_iter()
        .filter_map(|action| match action {
            Action::ActivateMana {
                card, production, ..
            } if card == plaza => Some(production),
            _ => None,
        })
        .collect::<Vec<_>>();
    production.sort_unstable();
    assert_eq!(
        production,
        vec![
            [0, 0, 0, 0, 0, 1],
            [0, 0, 0, 1, 0, 0],
            [0, 0, 1, 0, 0, 0],
            [0, 1, 0, 0, 0, 0],
            [1, 0, 0, 0, 0, 0],
        ]
    );
}

#[test]
fn junktroller_and_claws_keep_graveyard_choices_exact_and_draw_independently() {
    let player = Player::P0;
    let other = player.other();
    let mut game = scenario(player);
    let junk = put(&mut game, player, "Junktroller", Zone::Battlefield);
    let claws = put(&mut game, player, "Scrabbling Claws", Zone::Battlefield);
    let buried = put(&mut game, other, "Bear Cub", Zone::Graveyard);
    let chosen = put(&mut game, other, "Forest", Zone::Graveyard);
    let other_option = put(&mut game, other, "Island", Zone::Graveyard);
    let own = put(&mut game, player, "Shock", Zone::Graveyard);

    assert!(game.keywords(junk).contains(Keywords::DEFENDER));
    assert_eq!(
        game.stats(junk),
        Stats {
            power: 0,
            toughness: 6
        }
    );
    activate(&mut game, junk, 0, Some(Target::Card(buried)));
    settle(&mut game);
    assert_eq!(game.object_view(buried).zone, Zone::Library);
    assert_eq!(
        game.state.players[other.index()].library.first(),
        Some(&buried)
    );

    activate(&mut game, claws, 0, Some(Target::Player(other)));
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert_eq!(game.actor(), Some(other));
    let exile = Action::Sacrifice {
        object: game.object_ref(chosen),
    };
    assert!(!game.legal_actions().contains(&Action::Sacrifice {
        object: game.object_ref(own)
    }));
    act(&mut game, exile);
    settle(&mut game);
    assert_eq!(game.object_view(chosen).zone, Zone::Exile);
    assert_eq!(game.object_view(other_option).zone, Zone::Graveyard);
    let start = game.library_card_count(player);
    activate(&mut game, claws, 1, Some(Target::Card(own)));
    settle(&mut game);
    assert_eq!(game.object_view(claws).zone, Zone::Graveyard);
    assert_eq!(game.object_view(own).zone, Zone::Exile);
    assert_eq!(game.library_card_count(player), start - 1);
}

#[test]
fn screaming_shield_grants_the_bear_the_tap_cost_and_tome_observes_cast_colors() {
    let player = Player::P0;
    let other = player.other();
    let mut game = scenario(player);
    let equipped = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut game, other, "Bear Cub", Zone::Battlefield);
    let shield = put(&mut game, player, "Screaming Shield", Zone::Battlefield);
    let tome = put(
        &mut game,
        player,
        "Tome of the Guildpact",
        Zone::Battlefield,
    );

    let grant = Action::AnnounceAttachedAbility {
        grantor: game.object_ref(shield),
        ability: 0,
    };
    assert!(!game.legal_actions().contains(&grant));
    activate(&mut game, shield, 1, Some(Target::Card(equipped)));
    settle(&mut game);
    assert_eq!(
        game.stats(equipped),
        Stats {
            power: 2,
            toughness: 5
        }
    );
    let start = game.library_card_count(other);
    act(&mut game, grant);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(other),
        },
    );
    pay(&mut game);
    assert!(game.object_view(equipped).tapped);
    assert!(!game.object_view(shield).tapped);
    game.move_object(shield, Zone::Graveyard);
    settle(&mut game);
    assert_eq!(game.library_card_count(other), start - 3);

    let start = game.library_card_count(player);
    let spell = put(&mut game, player, "Mortify", Zone::Hand);
    cast(&mut game, spell, Some(Target::Card(enemy)));
    settle(&mut game);
    assert_eq!(game.library_card_count(player), start - 1);
    let opt = put(&mut game, player, "Shock", Zone::Hand);
    cast(&mut game, opt, Some(Target::Player(other)));
    settle(&mut game);
    assert_eq!(game.library_card_count(player), start - 1);
    assert!(game.legal_actions().iter().any(|action| matches!(action,
        Action::ActivateMana { card, production, .. } if *card == tome && *production == [0, 0, 0, 1, 0, 0]
    )));
}

#[test]
fn rna_factories_preserve_characteristics_and_domri_emblem_creates_a_beast_on_either_end_step() {
    let player = Player::P0;
    let other = player.other();
    for turn_player in [player, other] {
        let mut game = scenario(turn_player);
        spawn(
            &mut game,
            player,
            Card::from_catalogue_id(11426),
            Zone::Command,
        );
        game.begin_step(Step::End);
        game.prepare_triggers();
        settle(&mut game);
        let beast = game
            .state
            .objects
            .iter()
            .position(|object| {
                object.zone == Zone::Battlefield && object.card == Card::from_catalogue_id(11424)
            })
            .unwrap() as CardId;
        assert_eq!(game.object_view(beast).controller, player);
        assert_eq!(game.object_view(beast).colors, 24);
        assert_eq!(
            game.stats(beast),
            Stats {
                power: 4,
                toughness: 4
            }
        );
        assert!(game.keywords(beast).contains(Keywords::TRAMPLE));
    }
    let mut game = scenario(player);
    for (factory, (power, toughness), keyword) in [
        (11420, (0, 2), Keywords::NONE),
        (11421, (3, 3), Keywords::NONE),
        (11422, (3, 3), Keywords::NONE),
        (11423, (2, 2), Keywords::NONE),
        (11425, (4, 4), Keywords::FLYING.union(Keywords::VIGILANCE)),
    ] {
        let token = spawn(
            &mut game,
            player,
            Card::from_catalogue_id(factory),
            Zone::Battlefield,
        );
        assert_eq!(game.stats(token), Stats { power, toughness });
        assert_eq!(game.keywords(token), keyword);
    }
}

#[test]
fn the_benthid_illusion_prevents_its_exact_attacker_from_untapping_once() {
    let player = Player::P0;
    let other = player.other();
    let mut game = scenario(other);
    let attacker = put(&mut game, other, "Bear Cub", Zone::Battlefield);
    let illusion = spawn(
        &mut game,
        player,
        Card::from_catalogue_id(11420),
        Zone::Battlefield,
    );
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    act(&mut game, Action::Attack { card: attacker });
    act(&mut game, Action::FinishAttackers);
    for _ in 0..4 {
        if game.state.pending == Pending::Blockers {
            break;
        }
        act(&mut game, Action::Pass);
    }
    act(
        &mut game,
        Action::Block {
            blocker: illusion,
            attacker,
        },
    );
    act(&mut game, Action::FinishBlockers);
    settle(&mut game);
    game.untap_objects(&[attacker], untap_rules::UntapCause::ControllerStep(other));
    assert!(game.object_view(attacker).tapped);
    game.untap_objects(&[attacker], untap_rules::UntapCause::ControllerStep(other));
    assert!(!game.object_view(attacker).tapped);
}
