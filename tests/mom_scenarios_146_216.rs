//! March of the Machine scenarios for collector numbers 146 through 216.

mod support;

use rustmage as _;
use rustmage_core::cards::*;
use rustmage_core::engine::*;
use support::*;

const ACTIVE: Player = Player::P0;

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn advance_to_next_turn(game: &mut Game) {
    let original_turn = game.state.turn;
    for _ in 0..24 {
        if game.state.turn != original_turn {
            return;
        }
        let action = match game.state.pending {
            Pending::Attackers => Action::FinishAttackers,
            Pending::Blockers => Action::FinishBlockers,
            Pending::Priority => Action::Pass,
            ref pending => panic!("unexpected pending action at turn boundary: {pending:?}"),
        };
        act(game, action);
    }
    panic!("failed to advance to the next turn");
}

fn activate(game: &mut Game, card: CardId, target: Option<Target>) {
    act(
        game,
        Action::AnnounceActivate {
            card,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    if let Some(target) = target {
        act(game, Action::ChooseTarget { target });
    }
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
    pay(game);
}

#[test]
fn reinforcement_tokens_can_convoke_both_red_spells() {
    let mut game = scenario(ACTIVE);
    let reinforcements = put(&mut game, ACTIVE, "Ral's Reinforcements", Zone::Hand);
    let dragon = put(&mut game, ACTIVE, "Shivan Branch-Burner", Zone::Hand);
    let flames = put(&mut game, ACTIVE, "Stoke the Flames", Zone::Hand);
    cast(&mut game, reinforcements, None);
    settle(&mut game);

    let elementals: Vec<CardId> = game
        .state
        .objects
        .iter()
        .enumerate()
        .filter(|(_, object)| {
            object.card == Card::from_catalogue_id(6071) && object.zone == Zone::Battlefield
        })
        .map(|(id, _)| id as CardId)
        .collect();
    let [first, second] = elementals[..] else {
        panic!("expected two Elemental tokens");
    };
    for token in [first, second] {
        let view = game.object_view(token);
        assert!(view.is_token() && view.has_subtype("Elemental"));
        assert_eq!(view.controller, ACTIVE);
        assert_eq!(stats(&game, token), (1, 1));
    }

    game.state.players[ACTIVE.index()].mana = [0, 0, 0, 1, 0, 2];
    act(&mut game, Action::AnnounceCast { card: flames });
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(ACTIVE.other()),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    act(&mut game, Action::BeginConvoke);
    let object = game.object_ref(first);
    act(
        &mut game,
        Action::ChooseConvoker {
            object,
            contribution: ConvokeContribution::Red,
        },
    );
    pay(&mut game);
    settle(&mut game);
    assert!(game.object_view(first).tapped);
    assert!(!game.object_view(second).tapped);
    assert_eq!(game.state.players[ACTIVE.other().index()].life, 16);

    game.state.players[ACTIVE.index()].mana = [0, 0, 0, 1, 0, 5];
    act(&mut game, Action::AnnounceCast { card: dragon });
    act(&mut game, Action::BeginConvoke);
    let object = game.object_ref(second);
    act(
        &mut game,
        Action::ChooseConvoker {
            object,
            contribution: ConvokeContribution::Red,
        },
    );
    pay(&mut game);
    settle(&mut game);
    assert!(game.object_view(second).tapped);
    assert_eq!(stats(&game, dragon), (4, 4));
    assert!(game
        .keywords(dragon)
        .contains(Keywords::FLYING.union(Keywords::HASTE)));
}

#[test]
fn arachnoid_adaptation_untaps_and_temporarily_boosts_even_an_opposing_creature() {
    let mut game = scenario(ACTIVE);
    let bear = put(&mut game, ACTIVE.other(), "Bear Cub", Zone::Battlefield);
    game.state.objects[bear as usize].tapped = true;
    let trick = put(&mut game, ACTIVE, "Arachnoid Adaptation", Zone::Hand);
    cast(&mut game, trick, Some(Target::Card(bear)));
    settle(&mut game);
    assert!(!game.object_view(bear).tapped);
    assert_eq!(stats(&game, bear), (4, 4));
    assert!(game.keywords(bear).contains(Keywords::REACH));

    advance_to_next_turn(&mut game);
    assert_eq!(stats(&game, bear), (2, 2));
    assert!(!game.keywords(bear).contains(Keywords::REACH));
}

#[test]
fn converter_beast_incubates_with_five_counters_and_preserves_identity_on_transform() {
    let mut game = scenario(ACTIVE);
    let beast = put(&mut game, ACTIVE, "Converter Beast", Zone::Hand);
    cast(&mut game, beast, None);
    settle(&mut game);
    assert_eq!(stats(&game, beast), (0, 1));
    let incubator = game
        .state
        .objects
        .iter()
        .position(|object| {
            object.card == Card::from_catalogue_id(6068) && object.zone == Zone::Battlefield
        })
        .unwrap() as CardId;
    let original = game.object_view(incubator);
    assert_eq!(original.kinds, 16);
    assert_eq!(game.counter_count(incubator, CounterKind::PlusOne), 5);
    activate(&mut game, incubator, None);
    settle(&mut game);

    let transformed = game.object_view(incubator);
    assert_eq!(transformed.reference, original.reference);
    assert!(transformed.is_token() && transformed.has_subtype("Phyrexian"));
    assert_eq!(transformed.kinds, 17);
    assert_eq!(stats(&game, incubator), (5, 5));
}

#[test]
fn copper_host_crusher_has_trample_and_rejects_only_the_opponents_target() {
    let mut game = scenario(ACTIVE);
    let crusher = put(&mut game, ACTIVE, "Copper Host Crusher", Zone::Hand);
    cast(&mut game, crusher, None);
    settle(&mut game);
    assert_eq!(stats(&game, crusher), (8, 8));
    assert!(game
        .keywords(crusher)
        .contains(Keywords::TRAMPLE.union(Keywords::HEXPROOF)));

    let friendly = put(&mut game, ACTIVE, "Arachnoid Adaptation", Zone::Hand);
    cast(&mut game, friendly, Some(Target::Card(crusher)));
    settle(&mut game);
    assert_eq!(stats(&game, crusher), (10, 10));

    let mut game = scenario(ACTIVE.other());
    let crusher = put(&mut game, ACTIVE, "Copper Host Crusher", Zone::Battlefield);
    let hostile = put(
        &mut game,
        ACTIVE.other(),
        "Arachnoid Adaptation",
        Zone::Hand,
    );
    let other_bear = put(&mut game, ACTIVE.other(), "Bear Cub", Zone::Battlefield);
    act(&mut game, Action::AnnounceCast { card: hostile });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(crusher),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(other_bear),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    pay(&mut game);
    settle(&mut game);
}

#[test]
fn blademaster_can_pay_for_multiple_boosts_and_rottentail_exile_is_a_sorcery_cost() {
    let mut game = scenario(ACTIVE);
    let blademaster = put(
        &mut game,
        ACTIVE,
        "Iridescent Blademaster",
        Zone::Battlefield,
    );
    let rot = put(&mut game, ACTIVE, "Placid Rottentail", Zone::Graveyard);
    activate(&mut game, blademaster, None);
    reject(
        &mut game,
        Action::AnnounceActivate {
            card: rot,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    activate(&mut game, blademaster, None);
    settle(&mut game);
    assert_eq!(stats(&game, blademaster), (6, 6));

    game.state.players[ACTIVE.index()].mana = [0, 0, 0, 0, 1, 2];
    activate(&mut game, rot, Some(Target::Card(blademaster)));
    assert_eq!(game.object_view(rot).zone, Zone::Exile);
    assert_eq!(game.counter_count(blademaster, CounterKind::PlusOne), 0);
    settle(&mut game);
    assert_eq!(game.counter_count(blademaster, CounterKind::PlusOne), 2);
    assert_eq!(stats(&game, blademaster), (8, 8));

    let live = put(&mut game, ACTIVE, "Placid Rottentail", Zone::Battlefield);
    assert_eq!(stats(&game, live), (1, 1));
    assert!(game.keywords(live).contains(Keywords::VIGILANCE));
}

#[test]
fn assailant_backs_up_an_opposing_creature_without_transferring_its_intrinsic_ability() {
    let mut game = scenario(ACTIVE);
    let bear = put(&mut game, ACTIVE.other(), "Bear Cub", Zone::Battlefield);
    let assailant = put(&mut game, ACTIVE, "Serpent-Blade Assailant", Zone::Hand);
    cast(&mut game, assailant, None);
    pass_pair(&mut game);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(bear),
        },
    );
    settle(&mut game);
    assert_eq!(stats(&game, bear), (3, 3));
    assert!(game.keywords(bear).contains(Keywords::DEATHTOUCH));
    assert_eq!(stats(&game, assailant), (2, 1));
    assert!(game.keywords(assailant).contains(Keywords::DEATHTOUCH));

    advance_to_next_turn(&mut game);
    assert_eq!(stats(&game, bear), (3, 3));
    assert!(!game.keywords(bear).contains(Keywords::DEATHTOUCH));
    assert!(game.keywords(assailant).contains(Keywords::DEATHTOUCH));
}

#[test]
fn timberland_ancient_can_be_cast_or_discarded_to_find_and_reveal_a_nonbasic_forest() {
    let mut game = scenario(ACTIVE);
    let ancient = put(&mut game, ACTIVE, "Timberland Ancient", Zone::Hand);
    let forest = put(&mut game, ACTIVE, "Lush Portico", Zone::Library);
    let island = put(&mut game, ACTIVE, "Island", Zone::Library);
    let mut creature = game.clone();
    cast(&mut creature, ancient, None);
    settle(&mut creature);
    assert_eq!(stats(&creature, ancient), (6, 5));
    assert!(creature
        .keywords(ancient)
        .contains(Keywords::REACH.union(Keywords::TRAMPLE)));

    game.state.players[ACTIVE.index()].mana = [0, 0, 0, 0, 0, 2];
    activate(&mut game, ancient, None);
    assert_eq!(game.object_view(ancient).zone, Zone::Graveyard);
    assert_eq!(game.state.players[ACTIVE.index()].mana, [0; 6]);
    pass_pair(&mut game);
    reject(&mut game, Action::ChooseSearch { card: island });
    act(&mut game, Action::ChooseSearch { card: forest });
    if game.legal_actions().contains(&Action::FinishSearch) {
        act(&mut game, Action::FinishSearch);
    }
    assert_eq!(game.object_view(forest).zone, Zone::Hand);
    assert!(game
        .observe(ACTIVE.other())
        .known_hand
        .contains(&game.object_ref(forest)));
}
