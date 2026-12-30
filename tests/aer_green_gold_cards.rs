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
        match &game.state.pending {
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

    let turn = game.state.turn;
    advance(&mut game, |g| {
        g.state.active == P && g.state.step == Step::Main1 && g.state.turn > turn
    });
    advance(&mut game, |g| g.state.pending == Pending::Attackers);
    act(&mut game, Action::Attack { card: basker });
    act(&mut game, Action::FinishAttackers);
    pass_pair(&mut game);
    assert_eq!(player_energy(&game), 14);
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
        .filter(|(_, object)| {
            object.zone == Zone::Battlefield && object.card == Card::from_catalogue_id(5266)
        })
        .map(|(id, _)| game.object_view(id as CardId))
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
    for (name, printed_stats) in [
        ("Ridgescale Tusker", (5, 5)),
        ("Web-Warriors", (4, 3)),
        ("Supply Runners", (2, 2)),
    ] {
        let mut game = scenario(P);
        let own = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
        let foe = put(&mut game, P.other(), "Hill Giant", Zone::Battlefield);
        let stone = put(&mut game, P, "Mind Stone", Zone::Battlefield);
        let source = cast_permanent(&mut game, name);
        assert_eq!(game.counter_count(own, CounterKind::PlusOne), 1);
        for unaffected in [source, foe, stone] {
            assert_eq!(game.counter_count(unaffected, CounterKind::PlusOne), 0);
        }
        assert_eq!(
            (
                game.object_view(source).power,
                game.object_view(source).toughness
            ),
            printed_stats
        );
    }
}

fn target(card: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(card),
    }
}

fn finish_library(game: &mut Game) {
    for _ in 0..8 {
        let actions = game.legal_actions();
        if actions.contains(&Action::FinishLibrarySelection) {
            act(game, Action::FinishLibrarySelection);
        } else if let Some(action) = actions.into_iter().find(|a| {
            matches!(
                a,
                Action::SelectLibrary { .. } | Action::OrderLibraryBottom { .. }
            )
        }) {
            act(game, action);
        } else {
            return;
        }
    }
    panic!("unexpected library continuation");
}

fn search_graveyard(game: &mut Game, card: CardId) {
    act(
        game,
        Action::ChooseSearchZones {
            library: false,
            graveyard: true,
        },
    );
    act(game, Action::ChooseSearch { card });
    act(game, Action::FinishSearch);
    settle(game);
}

#[test]
fn cowl_and_hidden_stockpile_use_private_scry_and_public_end_step_revolt() {
    let mut game = scenario(P);
    let stockpile = cast_permanent(&mut game, "Hidden Stockpile");
    let fodder = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let top = put(&mut game, P, "Shock", Zone::Library);
    choose(
        &mut game,
        |a| matches!(a, Action::AnnounceActivate { card, ability: 0, .. } if *card == stockpile),
    );
    let object = game.object_ref(fodder);
    act(&mut game, Action::ChooseAdditionalCost { object });
    pay(&mut game);
    pass_pair(&mut game);
    assert!(game.observe(P).library_choice.is_some());
    assert!(game.observe(P.other()).library_choice.is_none());
    let scry = game.legal_actions().into_iter().find(|a| matches!(a, Action::ArrangeLibrary { card, destination: rustmage_core::engine::LibraryDestination::Top } if *card == top)).unwrap();
    act(&mut game, scry);
    settle(&mut game);
    assert_eq!(game.object_view(fodder).zone, Zone::Graveyard);
    advance(&mut game, |g| !g.state.stack.is_empty());
    settle(&mut game);
    assert_eq!(
        game.state
            .objects
            .iter()
            .filter(|o| o.zone == Zone::Battlefield && o.card == Card::from_catalogue_id(5487))
            .count(),
        1
    );

    let mut cowl = scenario(P);
    cast_permanent(&mut cowl, "Aid from the Cowl");
    tap_sacrifice_artifact(&mut cowl);
    let under = put(&mut cowl, P, "Forest", Zone::Library);
    let reveal = put(&mut cowl, P, "Grizzly Bears", Zone::Library);
    advance(&mut cowl, |g| !g.state.stack.is_empty());
    pass_pair(&mut cowl);
    let public = cowl.observe(P.other()).library_selection.unwrap();
    assert!(public.public);
    assert_eq!(public.remaining[0].id, reveal);
    let mut enter = cowl.clone();
    act(&mut enter, Action::SelectLibrary { card: reveal });
    finish_library(&mut enter);
    settle(&mut enter);
    assert!(enter.on_battlefield(reveal));
    let mut bottom = cowl.clone();
    act(&mut bottom, Action::FinishLibrarySelection);
    act(&mut bottom, Action::OrderLibraryBottom { card: reveal });
    finish_library(&mut bottom);
    assert_eq!(bottom.top_library_card(P), Some(under));
    assert_eq!(
        bottom.state.players[P.index()].library.first().copied(),
        Some(reveal)
    );
    finish_library(&mut cowl);
    assert_eq!(cowl.top_library_card(P), Some(reveal));
}

#[test]
fn unyielding_reveals_only_gets_permanents_exiles_and_grants_its_counter_batch() {
    let mut game = scenario(P);
    let walker = cast_permanent(&mut game, "Ajani Unyielding");
    let other = put(&mut game, P, "Karn, Scion of Urza", Zone::Battlefield);
    game.add_counter(other, CounterKind::Loyalty, 4);
    let yours = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let enemy = put(&mut game, P.other(), "Hill Giant", Zone::Battlefield);
    let instant = put(&mut game, P, "Shock", Zone::Library);
    let land = put(&mut game, P, "Treasure Vault", Zone::Library);
    let permanent = put(&mut game, P, "Mind Stone", Zone::Library);
    assert_eq!(game.counter_count(walker, CounterKind::Loyalty), 4);
    let mut reveal = game.clone();
    activate(&mut reveal, walker, 0, None);
    pass_pair(&mut reveal);
    finish_library(&mut reveal);
    settle(&mut reveal);
    assert_eq!(reveal.object_view(permanent).zone, Zone::Hand);
    assert_eq!(reveal.object_view(instant).zone, Zone::Library);
    assert_eq!(reveal.object_view(land).zone, Zone::Library);
    assert_eq!(reveal.counter_count(walker, CounterKind::Loyalty), 6);

    let mut exile = game.clone();
    activate(&mut exile, walker, 1, Some(Target::Card(enemy)));
    settle(&mut exile);
    assert_eq!(exile.object_view(enemy).zone, Zone::Exile);
    assert_eq!(exile.state.players[P.other().index()].life, 23);

    game.add_counter(walker, CounterKind::Loyalty, 6);
    activate(&mut game, walker, 2, None);
    settle(&mut game);
    assert_eq!(game.counter_count(walker, CounterKind::Loyalty), 1);
    assert_eq!(game.counter_count(other, CounterKind::Loyalty), 9);
    assert_eq!(game.counter_count(yours, CounterKind::PlusOne), 5);
    assert_eq!(game.counter_count(enemy, CounterKind::PlusOne), 0);
}

#[test]
fn valiant_protector_and_aid_prove_search_reveal_loyalty_and_exact_combat_prevention() {
    let mut game = scenario(P);
    let walker = put(&mut game, P, "Ajani, Valiant Protector", Zone::Graveyard);
    let creature = put(&mut game, P, "Grizzly Bears", Zone::Library);
    let skip = put(&mut game, P, "Shock", Zone::Library);
    let dealer = put(&mut game, P.other(), "Carnage Tyrant", Zone::Battlefield);
    let aid = put(&mut game, P, "Ajani's Aid", Zone::Hand);
    cast(&mut game, aid, None);
    pass_pair(&mut game);
    pass_pair(&mut game);
    search_graveyard(&mut game, walker);
    cast(&mut game, walker, None);
    settle(&mut game);
    assert_eq!(game.counter_count(walker, CounterKind::Loyalty), 4);
    let mut reveal = game.clone();
    activate(&mut reveal, walker, 1, None);
    pass_pair(&mut reveal);
    finish_library(&mut reveal);
    settle(&mut reveal);
    assert_eq!(reveal.object_view(creature).zone, Zone::Hand);
    assert_eq!(
        reveal.state.players[P.index()].library.first().copied(),
        Some(skip)
    );
    let mut smaller = game.clone();
    let bear = put(&mut smaller, P, "Grizzly Bears", Zone::Battlefield);
    activate(&mut smaller, walker, 0, Some(Target::Card(bear)));
    settle(&mut smaller);
    assert_eq!(smaller.counter_count(bear, CounterKind::PlusOne), 2);
    let mut ultimate = game.clone();
    let bear = put(&mut ultimate, P, "Grizzly Bears", Zone::Battlefield);
    ultimate.add_counter(walker, CounterKind::Loyalty, 8);
    activate(&mut ultimate, walker, 2, Some(Target::Card(bear)));
    settle(&mut ultimate);
    assert_eq!(ultimate.counter_count(bear, CounterKind::PlusOne), 20);
    assert!(
        ultimate
            .object_view(bear)
            .keywords
            .contains(Keywords::TRAMPLE)
    );

    advance(&mut game, |g| {
        g.state.active == P.other() && g.state.pending == Pending::Attackers
    });
    act(&mut game, Action::Attack { card: dealer });
    act(&mut game, Action::FinishAttackers);
    if game.actor() == Some(P.other()) {
        act(&mut game, Action::Pass);
    }
    activate(&mut game, aid, 0, None);
    pass_pair(&mut game);
    let object = game.object_ref(dealer);
    act(&mut game, Action::ChooseEffectObject { object });
    advance(&mut game, |g| g.state.step == Step::Main2);
    assert_eq!(game.state.players[P.index()].life, 20);
    assert_eq!(game.object_view(aid).zone, Zone::Graveyard);
}

#[test]
fn dark_intimations_resolves_untargeted_choices_then_marks_its_exact_cast() {
    let mut game = scenario(P);
    let walker = put(
        &mut game,
        P.other(),
        "Karn, Scion of Urza",
        Zone::Battlefield,
    );
    game.add_counter(walker, CounterKind::Loyalty, 4);
    let enemy_land = put(&mut game, P.other(), "Forest", Zone::Battlefield);
    let discard = put(&mut game, P.other(), "Mountain", Zone::Hand);
    let own = put(&mut game, P, "Grizzly Bears", Zone::Graveyard);
    let bolas = put(&mut game, P, "Nicol Bolas, God-Pharaoh", Zone::Hand);
    let dark = put(&mut game, P, "Dark Intimations", Zone::Hand);
    cast(&mut game, dark, None);
    pass_pair(&mut game);
    let object = game.object_ref(enemy_land);
    reject(&mut game, Action::Sacrifice { object });
    let object = game.object_ref(walker);
    act(&mut game, Action::Sacrifice { object });
    act(&mut game, Action::Discard { card: discard });
    let object = game.object_ref(own);
    act(&mut game, Action::SelectGraveyardReturn { object });
    if game.legal_actions().contains(&Action::FinishEffectChoice) {
        act(&mut game, Action::FinishEffectChoice);
    }
    settle(&mut game);
    assert_eq!(game.object_view(walker).zone, Zone::Graveyard);
    assert_eq!(game.object_view(discard).zone, Zone::Graveyard);
    assert_eq!(game.object_view(own).zone, Zone::Hand);
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 1);
    cast(&mut game, bolas, None);
    settle(&mut game);
    assert_eq!(game.object_view(dark).zone, Zone::Exile);
    assert_eq!(game.counter_count(bolas, CounterKind::Loyalty), 8);
}

#[test]
fn awakening_animates_a_land_but_leaves_an_uncrewed_vehicle_a_vehicle() {
    let mut game = scenario(P);
    let spell = put(&mut game, P, "Lifecraft Awakening", Zone::Hand);
    let land = put(&mut game, P, "Darksteel Citadel", Zone::Battlefield);
    let vehicle = put(&mut game, P, "High-Speed Hoverbike", Zone::Battlefield);
    let opposing = put(&mut game, P.other(), "Mind Stone", Zone::Battlefield);
    act(&mut game, Action::AnnounceCast { card: spell });
    act(&mut game, Action::ChooseX { value: 2 });
    reject(&mut game, target(opposing));
    for recipient in [land, vehicle] {
        let mut branch = game.clone();
        act(&mut branch, target(recipient));
        pay(&mut branch);
        assert_eq!(branch.state.stack.last().unwrap().mana_value(), 3);
        settle(&mut branch);
        let result = branch.object_view(recipient);
        assert_eq!(branch.counter_count(recipient, CounterKind::PlusOne), 2);
        if recipient == land {
            assert_eq!(result.kinds & 19, 19);
            assert_eq!((result.power, result.toughness), (2, 2));
            assert!(result.has_subtype("Construct"));
        } else {
            assert!(!result.is_creature());
            assert!(result.has_subtype("Vehicle"));
        }
    }
}

#[test]
fn revolutionary_and_constrictor_add_existing_kinds_for_permanent_and_player() {
    let mut game = scenario(P);
    let snake = cast_permanent(&mut game, "Winding Constrictor");
    let artifact = put(&mut game, P, "Mind Stone", Zone::Battlefield);
    game.add_counter(artifact, CounterKind::Stun, 1);
    game.add_counter(artifact, CounterKind::PlusOne, 1);
    game.state.players[P.index()].add_player_counter(PlayerCounterKind::Energy, 1);
    game.state.players[P.index()].add_player_counter(PlayerCounterKind::Experience, 1);
    let revolutionary = put(&mut game, P, "Maulfist Revolutionary", Zone::Hand);
    cast(&mut game, revolutionary, None);
    pass_pair(&mut game);
    let mut permanent = game.clone();
    act(&mut permanent, target(artifact));
    settle(&mut permanent);
    for kind in [CounterKind::Stun, CounterKind::PlusOne] {
        assert_eq!(permanent.counter_count(artifact, kind), 3);
    }
    assert_eq!(permanent.counter_count(artifact, CounterKind::Loyalty), 0);
    assert_eq!(
        (
            permanent.object_view(snake).power,
            permanent.object_view(snake).toughness
        ),
        (2, 3)
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(P),
        },
    );
    settle(&mut game);
    assert_eq!(player_energy(&game), 3);
    assert_eq!(
        game.state.players[P.index()].player_counter(PlayerCounterKind::Experience),
        3
    );
    let murder = put(&mut permanent, P, "Murder", Zone::Hand);
    assert!(
        permanent
            .object_view(revolutionary)
            .keywords
            .contains(Keywords::TRAMPLE)
    );
    cast(&mut permanent, murder, Some(Target::Card(revolutionary)));
    pass_pair(&mut permanent);
    act(&mut permanent, target(artifact));
    settle(&mut permanent);
    assert_eq!(permanent.counter_count(artifact, CounterKind::Stun), 5);
}

#[test]
fn onslaught_locks_the_announced_power_and_division_before_responses() {
    let mut game = scenario(P);
    let power = put(&mut game, P, "Hill Giant", Zone::Battlefield);
    let first = put(&mut game, P.other(), "Grizzly Bears", Zone::Battlefield);
    let second = put(&mut game, P.other(), "Llanowar Elves", Zone::Battlefield);
    let spell = put(&mut game, P, "Monstrous Onslaught", Zone::Hand);
    let murder = put(&mut game, P.other(), "Murder", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: spell });
    act(&mut game, target(first));
    act(&mut game, target(second));
    act(&mut game, Action::FinishTargets);
    act(&mut game, Action::AllocateTargetAmount { amount: 2 });
    if game
        .legal_actions()
        .contains(&Action::AllocateTargetAmount { amount: 1 })
    {
        act(&mut game, Action::AllocateTargetAmount { amount: 1 });
    }
    pay(&mut game);
    act(&mut game, Action::Pass);
    cast(&mut game, murder, Some(Target::Card(power)));
    settle(&mut game);
    for dead in [power, first, second] {
        assert_eq!(game.object_view(dead).zone, Zone::Graveyard);
    }
}

#[test]
fn oath_counters_the_live_creature_cohort_and_reduces_only_walker_generic_mana() {
    let mut game = scenario(P);
    let ally = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let foe = put(&mut game, P.other(), "Grizzly Bears", Zone::Battlefield);
    cast_permanent(&mut game, "Oath of Ajani");
    assert_eq!(game.counter_count(ally, CounterKind::PlusOne), 1);
    assert_eq!(game.counter_count(foe, CounterKind::PlusOne), 0);
    let walker = put(&mut game, P, "Karn, Scion of Urza", Zone::Hand);
    let creature = put(&mut game, P, "Hill Giant", Zone::Hand);
    game.state.players[P.index()].mana = [0, 0, 0, 1, 0, 2];
    reject(&mut game, Action::AnnounceCast { card: creature });
    cast(&mut game, walker, None);
    settle(&mut game);
    assert!(game.on_battlefield(walker));
    assert_eq!(game.state.players[P.index()].mana, [0; 6]);
}

#[test]
fn expertise_draws_live_power_before_its_optional_exact_free_hand_cast() {
    let mut game = scenario(P);
    put(&mut game, P, "Hill Giant", Zone::Battlefield);
    put(&mut game, P.other(), "Carnage Tyrant", Zone::Battlefield);
    let cheap = put(&mut game, P, "Mind Stone", Zone::Library);
    let expensive = put(&mut game, P, "Carnage Tyrant", Zone::Hand);
    let spell = put(&mut game, P, "Rishkar's Expertise", Zone::Hand);
    cast(&mut game, spell, None);
    pass_pair(&mut game);
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 3);
    let object = game.object_ref(expensive);
    reject(
        &mut game,
        Action::CastFreeDuringResolution {
            object,
            face: CastFace::Normal,
        },
    );
    let mut decline = game.clone();
    act(&mut decline, Action::FinishResolutionCasts);
    settle(&mut decline);
    assert_eq!(decline.object_view(cheap).zone, Zone::Hand);
    let object = game.object_ref(cheap);
    act(
        &mut game,
        Action::CastFreeDuringResolution {
            object,
            face: CastFace::Normal,
        },
    );
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    if game
        .legal_actions()
        .contains(&Action::FinishResolutionCasts)
    {
        act(&mut game, Action::FinishResolutionCasts);
    }
    settle(&mut game);
    assert!(game.on_battlefield(cheap));
}

#[test]
fn schemer_cell_uses_its_printed_mana_and_emblem_animates_each_combat() {
    let mut game = scenario(P);
    let walker = cast_permanent(&mut game, "Tezzeret the Schemer");
    let rock = put(&mut game, P, "Mind Stone", Zone::Battlefield);
    let other_rock = put(&mut game, P, "Darksteel Citadel", Zone::Battlefield);
    let enemy = put(&mut game, P.other(), "Hill Giant", Zone::Battlefield);
    assert_eq!(game.counter_count(walker, CounterKind::Loyalty), 5);
    let mut cell = game.clone();
    activate(&mut cell, walker, 0, None);
    settle(&mut cell);
    let token = cell
        .state
        .objects
        .iter()
        .enumerate()
        .find_map(|(id, object)| {
            (object.zone == Zone::Battlefield && object.card == Card::from_catalogue_id(17720))
                .then_some(id as CardId)
        })
        .unwrap();
    assert_eq!(cell.object_view(token).name(), "Etherium Cell");
    let before = cell.state.players[P.index()].mana[3];
    choose(&mut cell, |a| {
        matches!(a, Action::ActivateMana { card, production, .. }
        if *card == token && *production == [0, 0, 0, 1, 0, 0])
    });
    assert_eq!(cell.state.players[P.index()].mana[3], before + 1);
    assert!(!cell.on_battlefield(token));
    assert!(cell.state.stack.is_empty());

    let mut grow = game.clone();
    activate(&mut grow, walker, 1, Some(Target::Card(enemy)));
    settle(&mut grow);
    assert_eq!(
        (
            grow.object_view(enemy).power,
            grow.object_view(enemy).toughness
        ),
        (5, 1)
    );
    assert_eq!(grow.counter_count(walker, CounterKind::Loyalty), 3);

    game.add_counter(walker, CounterKind::Loyalty, 3);
    activate(&mut game, walker, 2, None);
    settle(&mut game);
    for (round, recipient) in [rock, other_rock].into_iter().enumerate() {
        advance(&mut game, |g| {
            matches!(g.state.pending, Pending::Targets { .. })
        });
        assert_eq!(game.state.step, Step::BeginCombat);
        reject(&mut game, target(enemy));
        act(&mut game, target(recipient));
        settle(&mut game);
        let object = game.object_view(recipient);
        assert_eq!((object.power, object.toughness), (5, 5));
        assert_eq!(object.kinds & 17, 17);
        if round == 1 {
            assert_ne!(object.kinds & 2, 0);
            assert!(game.object_view(rock).is_creature());
        }
    }
}

#[test]
fn betrayal_destroys_a_creature_then_reads_the_exact_named_graveyard() {
    let mut game = scenario(P);
    let victim = put(&mut game, P.other(), "Grizzly Bears", Zone::Battlefield);
    let expected = put(&mut game, P, "Tezzeret, Master of Metal", Zone::Graveyard);
    let other = put(&mut game, P, "Tezzeret the Schemer", Zone::Graveyard);
    let spell = put(&mut game, P, "Tezzeret's Betrayal", Zone::Hand);
    cast(&mut game, spell, Some(Target::Card(victim)));
    pass_pair(&mut game);
    assert_eq!(game.object_view(victim).zone, Zone::Graveyard);
    let known = game.state.players[P.index()].library.clone();
    let mut mismatch = game.clone();
    act(
        &mut mismatch,
        Action::ChooseSearchZones {
            library: false,
            graveyard: true,
        },
    );
    reject(&mut mismatch, Action::ChooseSearch { card: other });
    search_graveyard(&mut game, expected);
    assert_eq!(game.object_view(expected).zone, Zone::Hand);
    assert_eq!(game.state.players[P.index()].library, known);
    assert!(
        game.observe(P.other())
            .known_hand
            .contains(&game.object_ref(expected))
    );
}

#[test]
fn touch_animates_an_artifact_then_returns_it_after_a_nontargeted_wipe() {
    let mut game = scenario(P);
    let artifact = put(&mut game, P.other(), "Mind Stone", Zone::Battlefield);
    let not_artifact = put(&mut game, P.other(), "Hill Giant", Zone::Battlefield);
    let touch = put(&mut game, P, "Tezzeret's Touch", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: touch });
    reject(&mut game, target(not_artifact));
    act(&mut game, target(artifact));
    pay(&mut game);
    settle(&mut game);
    assert_eq!(
        game.object_view(touch).attached_to,
        Some(game.object_ref(artifact))
    );
    assert_eq!(
        (
            game.object_view(artifact).power,
            game.object_view(artifact).toughness
        ),
        (5, 5)
    );
    assert_eq!(game.object_view(artifact).kinds & 17, 17);
    let coat = put(&mut game, P, "Sugar Coat", Zone::Hand);
    cast(&mut game, coat, Some(Target::Card(artifact)));
    settle(&mut game);
    assert!(!game.object_view(artifact).is_creature());
    let wipe = put(&mut game, P, "Planar Cleansing", Zone::Hand);
    cast(&mut game, wipe, None);
    settle(&mut game);
    assert_eq!(game.object_view(artifact).zone, Zone::Hand);
    assert_eq!(game.object_view(artifact).owner, P.other());
    assert_eq!(game.object_view(touch).zone, Zone::Graveyard);
    assert_eq!(game.object_view(not_artifact).zone, Zone::Graveyard);
}

#[test]
fn master_of_metal_reveals_artifact_drains_and_steals_the_live_union() {
    let mut game = scenario(P);
    let walker = cast_permanent(&mut game, "Tezzeret, Master of Metal");
    let artifact = put(&mut game, P, "Mind Stone", Zone::Library);
    let skip = put(&mut game, P, "Grizzly Bears", Zone::Library);
    put(&mut game, P, "Mind Stone", Zone::Battlefield);
    put(&mut game, P, "Ornithopter", Zone::Battlefield);
    let enemy_artifact = put(
        &mut game,
        P.other(),
        "High-Speed Hoverbike",
        Zone::Battlefield,
    );
    let enemy_creature = put(&mut game, P.other(), "Carnage Tyrant", Zone::Battlefield);
    let neutral = put(&mut game, P.other(), "Forest", Zone::Battlefield);
    assert_eq!(game.counter_count(walker, CounterKind::Loyalty), 5);
    let mut reveal = game.clone();
    activate(&mut reveal, walker, 0, None);
    pass_pair(&mut reveal);
    finish_library(&mut reveal);
    settle(&mut reveal);
    assert_eq!(reveal.object_view(artifact).zone, Zone::Hand);
    assert_eq!(
        reveal.state.players[P.index()].library.first().copied(),
        Some(skip)
    );
    let mut drain = game.clone();
    activate(&mut drain, walker, 1, Some(Target::Player(P.other())));
    settle(&mut drain);
    assert_eq!(drain.state.players[P.other().index()].life, 18);
    game.add_counter(walker, CounterKind::Loyalty, 3);
    activate(&mut game, walker, 2, Some(Target::Player(P.other())));
    settle(&mut game);
    assert_eq!(game.object_view(enemy_artifact).controller, P);
    assert_eq!(game.object_view(enemy_creature).controller, P);
    assert_eq!(game.object_view(neutral).controller, P.other());
}

#[test]
fn rishkar_adds_counters_to_either_seat_and_funds_with_any_owned_creature_counter() {
    let mut game = scenario(P);
    let ally = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let enemy = put(&mut game, P.other(), "Hill Giant", Zone::Battlefield);
    let named = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let land = put(&mut game, P, "Forest", Zone::Battlefield);
    let cub = put(&mut game, P, "Bear Cub", Zone::Hand);
    let rishkar = put(&mut game, P, "Rishkar, Peema Renegade", Zone::Hand);
    game.add_counter(named, CounterKind::Stun, 1);
    game.add_counter(named, CounterKind::Shield, 1);
    cast(&mut game, rishkar, None);
    pass_pair(&mut game);
    let mut decline = game.clone();
    act(&mut decline, Action::FinishTargets);
    settle(&mut decline);
    assert_eq!(decline.counter_count(ally, CounterKind::PlusOne), 0);
    assert_eq!(decline.counter_count(enemy, CounterKind::PlusOne), 0);

    act(&mut game, target(ally));
    reject(&mut game, target(ally));
    act(&mut game, target(enemy));
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    settle(&mut game);
    assert_eq!(game.counter_count(ally, CounterKind::PlusOne), 1);
    assert_eq!(game.counter_count(enemy, CounterKind::PlusOne), 1);
    assert_eq!(game.counter_count(named, CounterKind::PlusOne), 0);
    assert!(game.object_view(rishkar).is_legendary());

    let green = [0, 0, 0, 0, 1, 0];
    let grants = |game: &Game, recipient: CardId| {
        game.legal_actions()
            .into_iter()
            .filter(|action| {
                matches!(action,
                    Action::TapGrantedMana { card, production, .. }
                        | Action::AnnounceGrantedMana { card, production, .. }
                        if *card == recipient && *production == green
                )
            })
            .collect::<Vec<_>>()
    };
    game.add_counter(rishkar, CounterKind::Shield, 1);
    assert!(grants(&game, rishkar).is_empty());
    let mut other_turn = game.clone();
    act(&mut other_turn, Action::Pass);
    assert!(grants(&other_turn, enemy).is_empty());

    game.state.players[P.index()].mana = [0; 6];
    act(&mut game, Action::AnnounceCast { card: cub });
    let actions = grants(&game, named);
    assert_eq!(actions.len(), 1);
    act(&mut game, actions[0].clone());
    act(&mut game, Action::TapMana { card: land });
    pay(&mut game);
    settle(&mut game);
    assert!(game.on_battlefield(cub));
    assert!(game.object_view(named).tapped);
    assert_eq!(game.counter_count(named, CounterKind::Stun), 1);
    assert_eq!(game.counter_count(named, CounterKind::Shield), 1);
}
