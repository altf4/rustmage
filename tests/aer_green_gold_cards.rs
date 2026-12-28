use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn activate(game: &mut Game, source: CardId, slot: u16, target: Option<Target>) {
    choose(game, |action| {
        matches!(action,
            Action::Activate { card, ability, target: t, .. } if *card == source && *ability == slot && *t == target
        ) || matches!(action, Action::AnnounceActivate { card, ability, .. } if *card == source && *ability == slot)
    });
    if matches!(game.state.pending, Pending::Targets { .. }) {
        if let Some(target) = target {
            act(game, Action::ChooseTarget { target });
        }
        if game.legal_actions().contains(&Action::FinishTargets) {
            act(game, Action::FinishTargets);
        }
    }
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
}

fn advance(game: &mut Game, stop: impl Fn(&Game) -> bool) {
    for _ in 0..48 {
        if stop(game) {
            return;
        }
        match game.state.pending {
            Pending::Attackers => act(game, Action::FinishAttackers),
            Pending::Blockers => act(game, Action::FinishBlockers),
            Pending::OrderTriggers { .. } => {
                choose(game, |a| matches!(a, Action::PutTrigger { .. }))
            }
            Pending::Priority => act(game, Action::Pass),
            other => panic!("unexpected progression {other:?}"),
        }
    }
    panic!("the game did not reach the requested state");
}

fn cast_permanent(game: &mut Game, name: &str) -> CardId {
    let id = put(game, P, name, Zone::Hand);
    cast(game, id, None);
    settle(game);
    id
}

fn player_energy(game: &Game) -> u64 {
    game.state.players[P.index()].player_counter(PlayerCounterKind::Energy)
}

fn tap_sacrifice_artifact(game: &mut Game) {
    let stone = put(game, P, "Mind Stone", Zone::Battlefield);
    activate(game, stone, 1, None);
    settle(game);
    assert_eq!(game.object_view(stone).zone, Zone::Graveyard);
}

#[test]
fn energy_attack_programs_pay_or_decline_and_keep_their_exact_outcomes() {
    for (name, gain) in [("Aether Herder", 2), ("Aetherstream Leopard", 1)] {
        let mut game = scenario(P);
        let source = cast_permanent(&mut game, name);
        let start = game.object_view(source);
        assert_eq!(start.keywords.contains(Keywords::TRAMPLE), gain == 1);
        assert_eq!(player_energy(&game), gain);
        let turn = game.state.turn;
        advance(&mut game, |g| {
            g.state.active == P && g.state.step == Step::Main1 && g.state.turn > turn
        });
        advance(&mut game, |g| g.state.pending == Pending::Attackers);
        act(&mut game, Action::Attack { card: source });
        act(&mut game, Action::FinishAttackers);
        pass_pair(&mut game);

        let mut declined = game.clone();
        act(&mut declined, Action::ChooseOptional { accept: false });
        assert_eq!(declined.object_view(source).power, start.power);
        assert_eq!(player_energy(&declined), gain);

        act(&mut game, Action::ChooseOptional { accept: true });
        assert_eq!(player_energy(&game), 0);
        if gain == 2 {
            let servo = game
                .state
                .objects
                .iter()
                .enumerate()
                .find_map(|(id, object)| {
                    (object.zone == Zone::Battlefield
                        && object.card == Card::from_catalogue_id(5487))
                    .then(|| game.object_view(id as CardId))
                })
                .unwrap();
            assert_eq!((servo.power, servo.toughness, servo.kinds), (1, 1, 17));
            assert!(!servo.attacking);
        } else {
            assert_eq!(
                (
                    game.object_view(source).power,
                    game.object_view(source).toughness
                ),
                (4, 3)
            );
        }
    }
}

#[test]
fn basker_seer_infusions_and_refiner_use_actual_energy_events() {
    let mut game = scenario(P);
    let bear = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let enemy = put(&mut game, P.other(), "Hill Giant", Zone::Battlefield);
    let basker = cast_permanent(&mut game, "Aetherwind Basker");
    assert_eq!(player_energy(&game), 2);
    assert!(
        game.object_view(basker)
            .keywords
            .contains(Keywords::TRAMPLE)
    );
    for expected in [8, 9] {
        activate(&mut game, basker, 0, None);
        settle(&mut game);
        assert_eq!(game.object_view(basker).power, expected);
    }
    assert_eq!(player_energy(&game), 0);

    let infusion = put(&mut game, P, "Highspire Infusion", Zone::Hand);
    cast(&mut game, infusion, Some(Target::Card(bear)));
    settle(&mut game);
    assert_eq!(
        (
            game.object_view(bear).power,
            game.object_view(bear).toughness
        ),
        (5, 5)
    );
    assert_eq!(player_energy(&game), 2);

    let drawn = game.state.players[P.index()].cards_drawn_this_turn;
    let refiner = cast_permanent(&mut game, "Rogue Refiner");
    assert_eq!(
        (
            game.object_view(refiner).power,
            game.object_view(refiner).toughness
        ),
        (3, 2)
    );
    assert_eq!(
        game.state.players[P.index()].cards_drawn_this_turn,
        drawn + 1
    );
    assert_eq!(player_energy(&game), 4);

    let seer = cast_permanent(&mut game, "Peema Aether-Seer");
    assert_eq!(player_energy(&game), 13);
    activate(&mut game, seer, 0, Some(Target::Card(enemy)));
    settle(&mut game);
    assert_eq!(player_energy(&game), 10);
    advance(&mut game, |g| g.state.pending == Pending::Attackers);
    act(&mut game, Action::Attack { card: bear });
    act(&mut game, Action::FinishAttackers);
    advance(&mut game, |g| g.state.pending == Pending::Blockers);
    reject(&mut game, Action::FinishBlockers);
    act(
        &mut game,
        Action::Block {
            blocker: enemy,
            attacker: bear,
        },
    );
    act(&mut game, Action::FinishBlockers);
}

#[test]
fn rampager_accumulates_two_energy_before_staying() {
    let mut game = scenario(P);
    let elephant = put(&mut game, P, "Greenbelt Rampager", Zone::Hand);
    for expected in [1, 2, 0] {
        cast(&mut game, elephant, None);
        settle(&mut game);
        assert_eq!(player_energy(&game), expected);
        assert_eq!(
            game.object_view(elephant).zone,
            if expected == 0 {
                Zone::Battlefield
            } else {
                Zone::Hand
            }
        );
    }
    assert_eq!(
        (
            game.object_view(elephant).power,
            game.object_view(elephant).toughness
        ),
        (3, 4)
    );
}

#[test]
fn revolt_entries_see_actual_prior_departures_and_rallier_returns_a_permanent() {
    let mut game = scenario(P);
    let mut no_departure = game.clone();
    let liberator = cast_permanent(&mut no_departure, "Greenwheel Liberator");
    assert_eq!(
        no_departure.counter_count(liberator, CounterKind::PlusOne),
        0
    );
    let land = put(&mut game, P, "Forest", Zone::Graveyard);
    let expensive = put(&mut game, P, "Hill Giant", Zone::Graveyard);
    tap_sacrifice_artifact(&mut game);
    let liberator = cast_permanent(&mut game, "Greenwheel Liberator");
    let renegade = cast_permanent(&mut game, "Narnam Renegade");
    assert_eq!(game.counter_count(liberator, CounterKind::PlusOne), 2);
    assert_eq!(game.counter_count(renegade, CounterKind::PlusOne), 1);
    assert!(
        game.object_view(renegade)
            .keywords
            .contains(Keywords::DEATHTOUCH)
    );
    let herbalists = put(&mut game, P, "Hidden Herbalists", Zone::Hand);
    cast(&mut game, herbalists, None);
    pass_pair(&mut game);
    let green = game.state.players[P.index()].mana[4];
    pass_pair(&mut game);
    assert_eq!(game.state.players[P.index()].mana[4], green + 2);

    let rallier = put(&mut game, P, "Renegade Rallier", Zone::Hand);
    cast(&mut game, rallier, None);
    pass_pair(&mut game);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(expensive),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(land),
        },
    );
    settle(&mut game);
    assert!(game.on_battlefield(land));
    assert!(!game.object_view(land).tapped);
}

#[test]
fn comrade_rechecks_its_planeswalker_when_combat_trigger_resolves() {
    let mut game = scenario(P);
    let comrade = cast_permanent(&mut game, "Ajani's Comrade");
    let ajani = cast_permanent(&mut game, "Ajani, Valiant Protector");
    let removal = put(&mut game, P.other(), "Hero's Downfall", Zone::Hand);
    advance(&mut game, |g| !g.state.stack.is_empty());
    let mut missing = game.clone();
    if missing.actor() == Some(P) {
        act(&mut missing, Action::Pass);
    }
    missing.state.players[P.other().index()].mana = [0, 0, 3, 0, 0, 0];
    cast(&mut missing, removal, Some(Target::Card(ajani)));
    settle(&mut missing);
    assert_eq!(missing.counter_count(comrade, CounterKind::PlusOne), 0);
    settle(&mut game);
    assert_eq!(game.counter_count(comrade, CounterKind::PlusOne), 1);
    assert!(
        game.object_view(comrade)
            .keywords
            .contains(Keywords::TRAMPLE)
    );
}

#[test]
fn boar_only_allows_larger_blockers_and_wheelsmith_closes_that_block() {
    let mut game = scenario(P);
    let boar = put(&mut game, P, "Outland Boar", Zone::Battlefield);
    let wheel = put(&mut game, P, "Renegade Wheelsmith", Zone::Battlefield);
    let small = put(&mut game, P.other(), "Grizzly Bears", Zone::Battlefield);
    let large = put(&mut game, P.other(), "Hill Giant", Zone::Battlefield);
    advance(&mut game, |g| g.state.pending == Pending::Attackers);
    act(&mut game, Action::Attack { card: boar });
    act(&mut game, Action::Attack { card: wheel });
    act(&mut game, Action::FinishAttackers);
    let mut ordinary = game.clone();
    act(
        &mut ordinary,
        Action::ChooseTarget {
            target: Target::Card(small),
        },
    );
    settle(&mut ordinary);
    advance(&mut ordinary, |g| g.state.pending == Pending::Blockers);
    act(
        &mut ordinary,
        Action::Block {
            blocker: large,
            attacker: boar,
        },
    );

    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(large),
        },
    );
    settle(&mut game);
    advance(&mut game, |g| g.state.pending == Pending::Blockers);
    for blocker in [small, large] {
        reject(
            &mut game,
            Action::Block {
                blocker,
                attacker: boar,
            },
        );
    }
    assert!(
        game.object_view(large)
            .keywords
            .contains(Keywords::CANT_BLOCK)
    );
}

#[test]
fn thopterist_uses_artifacts_for_generic_mana_and_creates_flying_thopters() {
    let mut game = scenario(P);
    let thopterist = put(&mut game, P, "Maverick Thopterist", Zone::Hand);
    let helpers: Vec<_> = (0..3)
        .map(|_| put(&mut game, P, "Ornithopter", Zone::Battlefield))
        .collect();
    let mana = [0, 1, 0, 1, 0, 0];
    game.state.players[P.index()].mana = mana;
    act(&mut game, Action::AnnounceCast { card: thopterist });
    act(&mut game, Action::BeginImprovise);
    for helper in helpers {
        let object = game.object_ref(helper);
        act(&mut game, Action::ChooseImproviser { object });
    }
    act(&mut game, Action::PayCosts { payment: mana });
    settle(&mut game);
    assert!(game.on_battlefield(thopterist));
    let tokens: Vec<_> = game
        .state
        .objects
        .iter()
        .enumerate()
        .filter_map(|(id, object)| {
            (object.zone == Zone::Battlefield && object.card == Card::from_catalogue_id(5266))
                .then(|| game.object_view(id as CardId))
        })
        .collect();
    assert_eq!(tokens.len(), 2);
    assert!(tokens.iter().all(|x| x.kinds == 17
        && (x.power, x.toughness) == (1, 1)
        && x.keywords.contains(Keywords::FLYING)));
}

#[test]
fn bandar_moves_chosen_counters_at_upkeep_and_can_move_them_all() {
    let mut game = scenario(P);
    let bandar = cast_permanent(&mut game, "Scrounging Bandar");
    let recipient = put(&mut game, P.other(), "Hill Giant", Zone::Battlefield);
    assert_eq!(game.counter_count(bandar, CounterKind::PlusOne), 2);
    advance(&mut game, |g| {
        matches!(g.state.pending, Pending::Targets { .. })
    });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(bandar),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(recipient),
        },
    );
    pass_pair(&mut game);
    assert_eq!(game.source_counter_choice().unwrap().maximum, 2);
    let mut partial = game.clone();
    act(
        &mut partial,
        Action::ChooseSourceCounterAmount { amount: 1 },
    );
    assert_eq!(partial.counter_count(bandar, CounterKind::PlusOne), 1);
    assert_eq!(partial.counter_count(recipient, CounterKind::PlusOne), 1);
    act(&mut game, Action::ChooseSourceCounterAmount { amount: 2 });
    settle(&mut game);
    assert_eq!(game.object_view(bandar).zone, Zone::Graveyard);
    assert_eq!(game.counter_count(recipient, CounterKind::PlusOne), 2);
}

#[test]
fn tusker_grants_counters_to_other_creatures_controlled_at_resolution() {
    let mut game = scenario(P);
    let own = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let foe = put(&mut game, P.other(), "Hill Giant", Zone::Battlefield);
    let stone = put(&mut game, P, "Mind Stone", Zone::Battlefield);
    let tusker = cast_permanent(&mut game, "Ridgescale Tusker");
    assert_eq!(game.counter_count(own, CounterKind::PlusOne), 1);
    for unaffected in [tusker, foe, stone] {
        assert_eq!(game.counter_count(unaffected, CounterKind::PlusOne), 0);
    }
    assert_eq!(
        (
            game.object_view(tusker).power,
            game.object_view(tusker).toughness
        ),
        (5, 5)
    );
}
