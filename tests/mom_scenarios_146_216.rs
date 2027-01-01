//! March of the Machine scenarios for collector numbers 146 through 216.

use crate::support::*;
use rustmage as _;
use rustmage_core::cards::*;
use rustmage_core::engine::*;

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
    assert!(
        game.keywords(dragon)
            .contains(Keywords::FLYING.union(Keywords::HASTE))
    );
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
    assert!(
        game.keywords(crusher)
            .contains(Keywords::TRAMPLE.union(Keywords::HEXPROOF))
    );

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
    assert!(
        creature
            .keywords(ancient)
            .contains(Keywords::REACH.union(Keywords::TRAMPLE))
    );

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
    assert!(
        game.observe(ACTIVE.other())
            .known_hand
            .contains(&game.object_ref(forest))
    );
}

#[test]
fn lithomantic_barrage_handles_white_and_nonwhite_creatures_and_remains_on_stack() {
    for (name, zone) in [
        ("Serra Angel", Zone::Graveyard),
        ("Hill Giant", Zone::Battlefield),
    ] {
        let mut game = scenario(ACTIVE);
        let target = put(&mut game, ACTIVE.other(), name, Zone::Battlefield);
        let barrage = put(&mut game, ACTIVE, "Lithomantic Barrage", Zone::Hand);
        let counter = put(&mut game, ACTIVE.other(), "Counterspell", Zone::Hand);
        assert!(game.object_view(barrage).card.cannot_be_countered());
        cast(&mut game, barrage, Some(Target::Card(target)));
        act(&mut game, Action::Pass);
        cast(&mut game, counter, Some(Target::Spell(barrage)));
        settle(&mut game);
        assert_eq!(game.object_view(target).zone, zone);
        if zone == Zone::Battlefield {
            assert_eq!(game.object_view(target).damage, 1);
        }
    }
}

#[test]
fn dreadship_incubates_then_crews_with_two_power() {
    let mut game = scenario(ACTIVE);
    let crewer = put(&mut game, ACTIVE, "Bear Cub", Zone::Battlefield);
    let ship = put(&mut game, ACTIVE, "Marauding Dreadship", Zone::Hand);
    cast(&mut game, ship, None);
    settle(&mut game);
    assert!(!game.object_view(ship).is_creature());
    let token = game
        .state
        .objects
        .iter()
        .position(|object| {
            object.card == Card::from_catalogue_id(6068) && object.zone == Zone::Battlefield
        })
        .unwrap() as CardId;
    assert_eq!(game.counter_count(token, CounterKind::PlusOne), 2);
    act(
        &mut game,
        Action::AnnounceActivate {
            card: ship,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    reject(&mut game, Action::FinishCrew);
    let object = game.object_ref(crewer);
    act(&mut game, Action::ChooseCrewer { object });
    act(&mut game, Action::FinishCrew);
    settle(&mut game);
    assert!(game.object_view(crewer).tapped);
    assert!(game.object_view(ship).is_creature());
    assert_eq!(stats(&game, ship), (4, 1));
    assert!(game.keywords(ship).contains(Keywords::HASTE));
}

#[test]
fn banesplitter_flashes_and_attaches_while_greatsword_convokes_and_equips() {
    let mut game = scenario(ACTIVE);
    let first = put(&mut game, ACTIVE, "Bear Cub", Zone::Battlefield);
    let second = put(&mut game, ACTIVE, "Hill Giant", Zone::Battlefield);
    let opposing = put(&mut game, ACTIVE.other(), "Bear Cub", Zone::Battlefield);
    let split = put(&mut game, ACTIVE, "Mirran Banesplitter", Zone::Hand);
    game.state.step = Step::End;
    cast(&mut game, split, None);
    pass_pair(&mut game);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(opposing),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(first),
        },
    );
    settle(&mut game);
    assert_eq!(stats(&game, first), (4, 2));

    reject(
        &mut game,
        Action::AnnounceActivate {
            card: split,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    game.state.step = Step::Main1;
    activate(&mut game, split, Some(Target::Card(second)));
    settle(&mut game);
    assert_eq!(stats(&game, first), (2, 2));
    assert_eq!(stats(&game, second), (5, 3));

    let sword = put(&mut game, ACTIVE, "Ramosian Greatsword", Zone::Hand);
    game.state.players[ACTIVE.index()].mana = [0, 0, 0, 0, 0, 4];
    act(&mut game, Action::AnnounceCast { card: sword });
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
    game.state.players[ACTIVE.index()].mana[5] = 2;
    activate(&mut game, sword, Some(Target::Card(first)));
    settle(&mut game);
    assert_eq!(stats(&game, first), (5, 3));
    assert!(game.keywords(first).contains(Keywords::TRAMPLE));
}

#[test]
fn volcanic_spite_bottoms_a_private_card_and_wrenn_allows_an_exiled_land_play() {
    let mut game = scenario(ACTIVE);
    let spell = put(&mut game, ACTIVE, "Volcanic Spite", Zone::Hand);
    let burn = put(&mut game, ACTIVE, "Shock", Zone::Hand);
    let victim = put(&mut game, ACTIVE.other(), "Hill Giant", Zone::Battlefield);
    let top = put(&mut game, ACTIVE, "Island", Zone::Library);
    cast(&mut game, spell, Some(Target::Card(victim)));
    pass_pair(&mut game);
    assert!(game.observe(ACTIVE.other()).effect_choice.is_none());
    let object = game.object_ref(burn);
    act(&mut game, Action::BottomHandCard { object });
    settle(&mut game);
    assert_eq!(game.object_view(victim).zone, Zone::Graveyard);
    assert_eq!(game.object_view(top).zone, Zone::Hand);
    assert_eq!(game.state.players[ACTIVE.index()].library[0], burn);

    let land = put(&mut game, ACTIVE, "Mountain", Zone::Library);
    let impulse = put(&mut game, ACTIVE, "Wrenn's Resolve", Zone::Hand);
    cast(&mut game, impulse, None);
    settle(&mut game);
    assert_eq!(game.object_view(land).zone, Zone::Exile);
    act(&mut game, Action::PlayLand { card: land });
    assert_eq!(game.object_view(land).zone, Zone::Battlefield);
}

#[test]
fn searing_barb_stops_a_surviving_blocker_and_incubates() {
    let mut game = scenario(ACTIVE);
    let defender = put(&mut game, ACTIVE.other(), "Hill Giant", Zone::Battlefield);
    let spell = put(&mut game, ACTIVE, "Searing Barb", Zone::Hand);
    cast(&mut game, spell, Some(Target::Card(defender)));
    settle(&mut game);
    assert_eq!(game.object_view(defender).damage, 2);
    assert!(game.keywords(defender).contains(Keywords::CANT_BLOCK));
    let token = game
        .state
        .objects
        .iter()
        .position(|object| {
            object.card == Card::from_catalogue_id(6068) && object.zone == Zone::Battlefield
        })
        .unwrap() as CardId;
    assert_eq!(game.counter_count(token, CounterKind::PlusOne), 1);
}

fn transform_with(game: &mut Game, card: CardId, route: ActivationCostRoute) {
    act(
        game,
        Action::AnnounceActivate {
            card,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    let choice = game
        .observe(ACTIVE)
        .cost_choices
        .into_iter()
        .find(|choice| choice.activation_route == Some(route))
        .unwrap();
    act(game, Action::ChooseActivationCost { cost: choice.index });
    pay(game);
}

fn finish_target_selection(game: &mut Game) {
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
}

#[test]
fn khenra_keeps_its_incarnation_and_doubles_its_prowess_after_both_payment_routes() {
    let mut game = scenario(ACTIVE);
    let source = put(&mut game, ACTIVE, "Khenra Spellspear", Zone::Battlefield);
    let front = put(&mut game, ACTIVE, "Shock", Zone::Hand);
    let back = put(&mut game, ACTIVE, "Shock", Zone::Hand);
    let object = game.object_ref(source);
    cast(&mut game, front, Some(Target::Player(ACTIVE.other())));
    settle(&mut game);
    assert_eq!(stats(&game, source), (3, 3));

    for route in [
        ActivationCostRoute::Printed,
        ActivationCostRoute::PhyrexianLife,
    ] {
        let mut branch = game.clone();
        branch.state.players[ACTIVE.index()].mana = [0, 1, 0, 1, 0, 3];
        transform_with(&mut branch, source, route);
        assert_eq!(
            branch.state.players[ACTIVE.index()].life,
            if route == ActivationCostRoute::Printed {
                20
            } else {
                18
            }
        );
        settle(&mut branch);
        assert_eq!(branch.object_ref(source), object);
        assert_eq!(branch.object_view(source).name, "Gitaxian Spellstalker");
        cast(&mut branch, back, Some(Target::Player(ACTIVE.other())));
        if branch
            .legal_actions()
            .iter()
            .any(|action| matches!(action, Action::PutTrigger { .. }))
        {
            choose(&mut branch, |action| {
                matches!(action, Action::PutTrigger { .. })
            });
        }
        assert_eq!(branch.state.stack.len(), 3);
        settle(&mut branch);
        assert_eq!(stats(&branch, source), (6, 6));
        assert!(branch.keywords(source).contains(Keywords::TRAMPLE));
    }
}

#[test]
fn goremonger_death_requires_an_opposing_creature_or_artifact_to_be_sacrificed() {
    let mut game = scenario(ACTIVE);
    let prankster = put(&mut game, ACTIVE, "Pyretic Prankster", Zone::Battlefield);
    let artifact = put(&mut game, ACTIVE.other(), "Short Bow", Zone::Battlefield);
    let land = put(&mut game, ACTIVE.other(), "Forest", Zone::Battlefield);
    let shock = put(&mut game, ACTIVE, "Shock", Zone::Hand);
    transform_with(&mut game, prankster, ActivationCostRoute::Printed);
    settle(&mut game);
    assert_eq!(stats(&game, prankster), (3, 2));
    cast(&mut game, shock, Some(Target::Card(prankster)));
    pass_pair(&mut game);
    pass_pair(&mut game);
    assert_eq!(game.actor(), Some(ACTIVE.other()));
    let object = game.object_ref(land);
    reject(&mut game, Action::Sacrifice { object });
    let object = game.object_ref(artifact);
    act(&mut game, Action::Sacrifice { object });
    settle(&mut game);
    assert_eq!(game.object_view(artifact).zone, Zone::Graveyard);
}

#[test]
fn herbology_instructor_gains_life_and_invoker_uses_its_live_power_on_transform() {
    let mut game = scenario(ACTIVE);
    let source = put(&mut game, ACTIVE, "Herbology Instructor", Zone::Hand);
    let target = put(&mut game, ACTIVE.other(), "Serra Angel", Zone::Battlefield);
    let buff = put(&mut game, ACTIVE, "Arachnoid Adaptation", Zone::Hand);
    cast(&mut game, source, None);
    settle(&mut game);
    assert_eq!(game.state.players[ACTIVE.index()].life, 23);

    transform_with(&mut game, source, ActivationCostRoute::PhyrexianLife);
    pass_pair(&mut game);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(target),
        },
    );
    cast(&mut game, buff, Some(Target::Card(source)));
    settle(&mut game);
    assert_eq!(game.state.players[ACTIVE.index()].life, 21);
    assert_eq!(stats(&game, source), (5, 5));
    assert_eq!(game.object_view(target).zone, Zone::Graveyard);
}

#[test]
fn ancient_imperiosaur_counts_only_committed_convokers_for_as_entry_counters() {
    let mut game = scenario(ACTIVE);
    let ancient = put(&mut game, ACTIVE, "Ancient Imperiosaur", Zone::Hand);
    let first = put(&mut game, ACTIVE, "Bear Cub", Zone::Battlefield);
    let second = put(&mut game, ACTIVE, "Bear Cub", Zone::Battlefield);
    let unused = put(&mut game, ACTIVE, "Bear Cub", Zone::Battlefield);
    game.state.players[ACTIVE.index()].mana = [0, 0, 0, 0, 0, 5];

    act(&mut game, Action::AnnounceCast { card: ancient });
    act(&mut game, Action::BeginConvoke);
    for crewer in [first, second] {
        let object = game.object_ref(crewer);
        act(
            &mut game,
            Action::ChooseConvoker {
                object,
                contribution: ConvokeContribution::Green,
            },
        );
    }
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.counter_count(ancient, CounterKind::PlusOne), 4);
    assert_eq!(stats(&game, ancient), (10, 10));
    assert!(!game.object_view(unused).tapped);
}

#[test]
fn polukranos_transforms_and_creates_one_token_of_each_hydra_when_it_dies() {
    let mut game = scenario(ACTIVE);
    let source = put(&mut game, ACTIVE, "Polukranos Reborn", Zone::Battlefield);
    assert!(game.keywords(source).contains(Keywords::REACH));
    transform_with(&mut game, source, ActivationCostRoute::Printed);
    settle(&mut game);
    assert_eq!(stats(&game, source), (6, 6));
    assert!(
        game.keywords(source)
            .contains(Keywords::REACH.union(Keywords::LIFELINK))
    );
    let shatter = put(&mut game, ACTIVE, "Shatter the Source", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: shatter });
    act(&mut game, Action::ChooseMode { mode: 0 });
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(source),
        },
    );
    finish_target_selection(&mut game);
    pay(&mut game);
    settle(&mut game);
    let tokens: Vec<_> = game
        .state
        .objects
        .iter()
        .enumerate()
        .filter(|(_, object)| {
            object.zone == Zone::Battlefield && object.card.token_info().is_some()
        })
        .map(|(id, _)| id as CardId)
        .collect();
    assert_eq!(tokens.len(), 2);
    let mut reach = 0;
    let mut lifelink = 0;
    for token in tokens {
        let view = game.object_view(token);
        assert!(view.has_subtype("Phyrexian") && view.has_subtype("Hydra"));
        assert_eq!(stats(&game, token), (3, 3));
        reach += usize::from(game.keywords(token).contains(Keywords::REACH));
        lifelink += usize::from(game.keywords(token).contains(Keywords::LIFELINK));
    }
    assert_eq!((reach, lifelink), (1, 1));
}

#[test]
fn cosmic_hunger_deals_damage_from_the_controlled_creature_to_a_distinct_target() {
    let mut game = scenario(ACTIVE);
    let source = put(
        &mut game,
        ACTIVE,
        "Serpent-Blade Assailant",
        Zone::Battlefield,
    );
    let creature = put(&mut game, ACTIVE.other(), "Serra Angel", Zone::Battlefield);
    let hunger = put(&mut game, ACTIVE, "Cosmic Hunger", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: hunger });
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(source),
        },
    );
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(source),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(creature),
        },
    );
    finish_target_selection(&mut game);
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(creature).zone, Zone::Graveyard);
    assert_eq!(game.object_view(source).damage, 0);
}

#[test]
fn fertilids_favor_lets_its_target_search_and_places_counters_on_a_separate_artifact() {
    let mut game = scenario(ACTIVE);
    let spell = put(&mut game, ACTIVE, "Fertilid's Favor", Zone::Hand);
    let artifact = put(&mut game, ACTIVE, "Short Bow", Zone::Battlefield);
    let basic = put(&mut game, ACTIVE.other(), "Plains", Zone::Library);
    let nonbasic = put(&mut game, ACTIVE.other(), "Lush Portico", Zone::Library);
    announce(
        &mut game,
        spell,
        &[Target::Player(ACTIVE.other()), Target::Card(artifact)],
    );
    pass_pair(&mut game);
    assert_eq!(game.actor(), Some(ACTIVE.other()));
    reject(&mut game, Action::ChooseSearch { card: nonbasic });
    act(&mut game, Action::ChooseSearch { card: basic });
    if game.legal_actions().contains(&Action::FinishSearch) {
        act(&mut game, Action::FinishSearch);
    }
    settle(&mut game);
    assert_eq!(game.object_view(basic).zone, Zone::Battlefield);
    assert!(game.object_view(basic).tapped);
    assert_eq!(game.counter_count(artifact, CounterKind::PlusOne), 2);
}

#[test]
fn dawn_incubates_twice_for_its_controllers_lands_and_skyline_grants_reach_after_transform() {
    let mut game = scenario(ACTIVE);
    let dawn = put(&mut game, ACTIVE, "Glistening Dawn", Zone::Hand);
    let skyline = put(&mut game, ACTIVE, "Tangled Skyline", Zone::Hand);
    put(&mut game, ACTIVE, "Plains", Zone::Battlefield);
    put(&mut game, ACTIVE, "Forest", Zone::Battlefield);
    put(&mut game, ACTIVE.other(), "Island", Zone::Battlefield);
    cast(&mut game, dawn, None);
    settle(&mut game);
    let tokens: Vec<_> = game
        .state
        .objects
        .iter()
        .enumerate()
        .filter(|(_, object)| {
            object.card == Card::from_catalogue_id(6068) && object.zone == Zone::Battlefield
        })
        .map(|(id, _)| id as CardId)
        .collect();
    assert_eq!(tokens.len(), 2);
    for token in tokens {
        assert_eq!(game.counter_count(token, CounterKind::PlusOne), 2);
    }

    cast(&mut game, skyline, None);
    settle(&mut game);
    assert_eq!(game.state.players[ACTIVE.index()].life, 25);
    let token = (0..game.state.objects.len())
        .rfind(|&id| {
            let object = &game.state.objects[id];
            object.card == Card::from_catalogue_id(6068) && object.zone == Zone::Battlefield
        })
        .unwrap() as CardId;
    assert_eq!(game.counter_count(token, CounterKind::PlusOne), 5);
    assert!(!game.keywords(token).contains(Keywords::REACH));
    activate(&mut game, token, None);
    settle(&mut game);
    assert!(game.keywords(token).contains(Keywords::REACH));
}

#[test]
fn seed_of_hope_chooses_only_an_actual_milled_permanent_and_life_is_unconditional() {
    for name in ["Rapid Rescue", "Seed of Hope"] {
        let mut game = scenario(ACTIVE);
        let spell = put(&mut game, ACTIVE, name, Zone::Hand);
        let old = put(&mut game, ACTIVE, "Plains", Zone::Graveyard);
        let land = put(&mut game, ACTIVE, "Island", Zone::Library);
        let instant = put(&mut game, ACTIVE, "Shock", Zone::Library);
        cast(&mut game, spell, None);
        pass_pair(&mut game);
        for illegal in [old, instant] {
            let object = game.object_ref(illegal);
            reject(
                &mut game,
                Action::RecoverMilled {
                    object: Some(object),
                },
            );
        }
        let mut decline = game.clone();
        act(&mut decline, Action::RecoverMilled { object: None });
        settle(&mut decline);
        assert_eq!(decline.state.players[ACTIVE.index()].life, 22);
        assert_eq!(decline.object_view(land).zone, Zone::Graveyard);
        let object = game.object_ref(land);
        act(
            &mut game,
            Action::RecoverMilled {
                object: Some(object),
            },
        );
        settle(&mut game);
        assert_eq!(game.object_view(land).zone, Zone::Hand);
        assert_eq!(game.state.players[ACTIVE.index()].life, 22);
    }
}

#[test]
fn wildwood_escort_returns_a_creature_and_is_exiled_instead_of_dying() {
    let mut game = scenario(ACTIVE);
    let escort = put(&mut game, ACTIVE, "Wildwood Escort", Zone::Hand);
    let creature = put(&mut game, ACTIVE, "Bear Cub", Zone::Graveyard);
    cast(&mut game, escort, None);
    pass_pair(&mut game);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(creature),
        },
    );
    settle(&mut game);
    assert_eq!(game.object_view(creature).zone, Zone::Hand);
    let burn = put(&mut game, ACTIVE, "Volcanic Spite", Zone::Hand);
    cast(&mut game, burn, Some(Target::Card(escort)));
    pass_pair(&mut game);
    act(&mut game, Action::DeclineEffectPayment);
    settle(&mut game);
    assert_eq!(game.object_view(escort).zone, Zone::Exile);
}

#[test]
fn nahiris_warcrafting_looks_at_actual_excess_and_allows_play_of_the_exiled_land() {
    let mut game = scenario(ACTIVE);
    let spell = put(&mut game, ACTIVE, "Nahiri's Warcrafting", Zone::Hand);
    let bear = put(&mut game, ACTIVE.other(), "Bear Cub", Zone::Battlefield);
    let excluded = put(&mut game, ACTIVE, "Plains", Zone::Library);
    for _ in 0..2 {
        put(&mut game, ACTIVE, "Bear Cub", Zone::Library);
    }
    let land = put(&mut game, ACTIVE, "Island", Zone::Library);
    cast(&mut game, spell, Some(Target::Card(bear)));
    pass_pair(&mut game);
    assert!(game.observe(ACTIVE.other()).library_selection.is_none());
    reject(&mut game, Action::SelectLibrary { card: excluded });
    act(&mut game, Action::SelectLibrary { card: land });
    if game
        .legal_actions()
        .contains(&Action::FinishLibrarySelection)
    {
        act(&mut game, Action::FinishLibrarySelection);
    }
    settle(&mut game);
    assert_eq!(game.object_view(bear).zone, Zone::Graveyard);
    assert_eq!(game.object_view(land).zone, Zone::Exile);
    act(&mut game, Action::PlayLand { card: land });
    assert_eq!(game.object_view(land).zone, Zone::Battlefield);
}

#[test]
fn overgrown_pest_can_reveal_a_double_faced_nonland_but_cannot_take_a_regular_creature() {
    let mut game = scenario(ACTIVE);
    let pest = put(&mut game, ACTIVE, "Overgrown Pest", Zone::Hand);
    let regular = put(&mut game, ACTIVE, "Bear Cub", Zone::Library);
    let transforming = put(&mut game, ACTIVE, "Khenra Spellspear", Zone::Library);
    cast(&mut game, pest, None);
    pass_pair(&mut game);
    pass_pair(&mut game);
    reject(&mut game, Action::SelectLibrary { card: regular });
    act(&mut game, Action::SelectLibrary { card: transforming });
    if game
        .legal_actions()
        .contains(&Action::FinishLibrarySelection)
    {
        act(&mut game, Action::FinishLibrarySelection);
    }
    settle(&mut game);
    assert_eq!(game.object_view(transforming).zone, Zone::Hand);
    assert!(
        game.observe(ACTIVE.other())
            .known_hand
            .contains(&game.object_ref(transforming))
    );
}

#[test]
fn portent_tracker_uses_the_live_battle_protector_and_can_untap_any_land() {
    let mut game = scenario(ACTIVE);
    let tracker = put(&mut game, ACTIVE, "Portent Tracker", Zone::Battlefield);
    let battle = put(
        &mut game,
        ACTIVE.other(),
        "@fixture/siege-front",
        Zone::Battlefield,
    );
    let land = put(&mut game, ACTIVE.other(), "Plains", Zone::Battlefield);
    game.state.objects[land as usize].tapped = true;
    game.add_counter(battle, CounterKind::Defense, 4);
    let reference = game.object_ref(battle);
    game.set_battle_protector(reference, ACTIVE);

    let mut land_branch = game.clone();
    activate(&mut land_branch, tracker, Some(Target::Card(land)));
    settle(&mut land_branch);
    assert!(!land_branch.object_view(land).tapped);

    act(
        &mut game,
        Action::AnnounceActivate {
            card: tracker,
            ability: 1,
            counter_payment: Counters::default(),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(battle),
        },
    );
    finish_target_selection(&mut game);
    pay(&mut game);
    let mut changed_protector = game.clone();
    changed_protector.change_controller(reference, ACTIVE);
    changed_protector.set_battle_protector(reference, ACTIVE.other());
    settle(&mut changed_protector);
    assert_eq!(
        changed_protector.counter_count(battle, CounterKind::Defense),
        3
    );
    settle(&mut game);
    assert_eq!(game.counter_count(battle, CounterKind::Defense), 5);
}

#[test]
fn tribute_draws_for_current_power_and_adds_two_counters_to_smaller_entrants() {
    let mut game = scenario(ACTIVE);
    let tribute = put(&mut game, ACTIVE, "Tribute to the World Tree", Zone::Hand);
    let bear = put(&mut game, ACTIVE, "Bear Cub", Zone::Hand);
    let giant = put(&mut game, ACTIVE, "Hill Giant", Zone::Hand);
    let top = put(&mut game, ACTIVE, "Island", Zone::Library);
    cast(&mut game, tribute, None);
    settle(&mut game);
    cast(&mut game, bear, None);
    settle(&mut game);
    assert_eq!(game.counter_count(bear, CounterKind::PlusOne), 2);
    assert_eq!(game.object_view(top).zone, Zone::Library);

    cast(&mut game, giant, None);
    settle(&mut game);
    assert_eq!(game.counter_count(giant, CounterKind::PlusOne), 0);
    assert_eq!(game.object_view(top).zone, Zone::Hand);
}

#[test]
fn vengeant_earth_lets_a_new_land_attack_and_requires_it_to_be_blocked() {
    let mut game = scenario(ACTIVE);
    let spell = put(&mut game, ACTIVE, "Vengeant Earth", Zone::Hand);
    let land = put(&mut game, ACTIVE, "Forest", Zone::Hand);
    let blocker = put(&mut game, ACTIVE.other(), "Bear Cub", Zone::Battlefield);
    act(&mut game, Action::PlayLand { card: land });
    cast(&mut game, spell, Some(Target::Card(land)));
    settle(&mut game);
    assert_eq!(game.object_view(land).kinds, 3);
    assert!(game.object_view(land).has_subtype("Forest"));
    assert!(game.object_view(land).has_subtype("Elemental"));
    assert_eq!(stats(&game, land), (4, 4));
    assert!(game.keywords(land).contains(Keywords::HASTE));
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    act(&mut game, Action::Attack { card: land });
    act(&mut game, Action::FinishAttackers);
    pass_pair(&mut game);
    reject(&mut game, Action::FinishBlockers);
    choose(
        &mut game,
        |action| matches!(action, Action::Block { blocker: card, .. } if *card == blocker),
    );
    act(&mut game, Action::FinishBlockers);
}

#[test]
fn karsus_hits_each_creature_before_defeat_and_the_back_face_burns_on_cast() {
    let mut game = scenario(ACTIVE);
    let siege = put(&mut game, ACTIVE, "Invasion of Karsus", Zone::Hand);
    let ours = put(&mut game, ACTIVE, "Bear Cub", Zone::Battlefield);
    let theirs = put(&mut game, ACTIVE.other(), "Hill Giant", Zone::Battlefield);
    let burn = put(&mut game, ACTIVE, "Stoke the Flames", Zone::Hand);
    let shock = put(&mut game, ACTIVE, "Shock", Zone::Hand);
    cast(&mut game, siege, None);
    settle(&mut game);
    assert_eq!(game.object_view(ours).zone, Zone::Graveyard);
    assert_eq!(game.object_view(theirs).zone, Zone::Graveyard);
    assert_eq!(game.counter_count(siege, CounterKind::Defense), 4);
    assert_eq!(
        game.object_view(siege).battle_protector,
        Some(ACTIVE.other())
    );

    cast(&mut game, burn, Some(Target::Card(siege)));
    pass_pair(&mut game);
    pass_pair(&mut game);
    let object = game.object_ref(siege);
    act(
        &mut game,
        Action::CastExiledDuringResolution {
            object,
            face: CastFace::Back,
        },
    );
    pay(&mut game);
    if game
        .legal_actions()
        .contains(&Action::FinishResolutionCasts)
    {
        act(&mut game, Action::FinishResolutionCasts);
    }
    settle(&mut game);
    assert_eq!(game.object_view(siege).name, "Refraction Elemental");
    cast(&mut game, shock, Some(Target::Player(ACTIVE.other())));
    settle(&mut game);
    assert_eq!(game.state.players[ACTIVE.other().index()].life, 16);
}

#[test]
fn tarkir_reveals_only_dragons_and_still_triggers_for_zero() {
    let mut game = scenario(ACTIVE);
    let siege = put(&mut game, ACTIVE, "Invasion of Tarkir", Zone::Hand);
    let dragon = put(&mut game, ACTIVE, "Shivan Branch-Burner", Zone::Hand);
    let bear = put(&mut game, ACTIVE, "Bear Cub", Zone::Hand);
    cast(&mut game, siege, None);
    pass_pair(&mut game);
    pass_pair(&mut game);
    assert!(game.observe(ACTIVE.other()).hand_choice.is_none());
    let object = Some(game.object_ref(bear));
    reject(&mut game, Action::ChooseHandCard { object });
    for reveal in [false, true] {
        let mut branch = game.clone();
        if reveal {
            let object = Some(branch.object_ref(dragon));
            act(&mut branch, Action::ChooseHandCard { object });
        }
        act(&mut branch, Action::ChooseHandCard { object: None });
        reject(
            &mut branch,
            Action::ChooseTarget {
                target: Target::Card(siege),
            },
        );
        act(
            &mut branch,
            Action::ChooseTarget {
                target: Target::Player(ACTIVE.other()),
            },
        );
        settle(&mut branch);
        assert_eq!(
            branch.state.players[ACTIVE.other().index()].life,
            if reveal { 17 } else { 18 }
        );
        assert_eq!(branch.object_view(dragon).zone, Zone::Hand);
    }
}

#[test]
fn muraganda_puts_its_counter_on_the_creature_before_it_fights() {
    let mut game = scenario(ACTIVE);
    let siege = put(&mut game, ACTIVE, "Invasion of Muraganda", Zone::Hand);
    let ally = put(&mut game, ACTIVE, "Bear Cub", Zone::Battlefield);
    let foe = put(&mut game, ACTIVE.other(), "Hill Giant", Zone::Battlefield);
    let trick = put(&mut game, ACTIVE, "Arachnoid Adaptation", Zone::Hand);
    cast(&mut game, trick, Some(Target::Card(ally)));
    settle(&mut game);
    cast(&mut game, siege, None);
    pass_pair(&mut game);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(ally),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(foe),
        },
    );
    finish_target_selection(&mut game);
    settle(&mut game);
    assert_eq!(game.counter_count(ally, CounterKind::PlusOne), 1);
    assert_eq!(stats(&game, ally), (5, 5));
    assert_eq!(game.object_view(ally).damage, 3);
    assert_eq!(game.object_view(foe).zone, Zone::Graveyard);
}

#[test]
fn ixalan_can_reveal_a_battle_and_shandalar_returns_permanents_from_its_owners_graveyard() {
    let mut game = scenario(ACTIVE);
    let ixalan = put(&mut game, ACTIVE, "Invasion of Ixalan", Zone::Hand);
    let available = put(&mut game, ACTIVE, "Invasion of Shandalar", Zone::Library);
    let flash = put(&mut game, ACTIVE, "Shock", Zone::Library);
    let battle = put(&mut game, ACTIVE, "Invasion of Tarkir", Zone::Graveyard);
    let forest = put(&mut game, ACTIVE, "Forest", Zone::Graveyard);
    let unrelated = put(&mut game, ACTIVE.other(), "Forest", Zone::Graveyard);
    cast(&mut game, ixalan, None);
    pass_pair(&mut game);
    pass_pair(&mut game);
    reject(&mut game, Action::SelectLibrary { card: flash });
    act(&mut game, Action::SelectLibrary { card: available });
    if game
        .legal_actions()
        .contains(&Action::FinishLibrarySelection)
    {
        act(&mut game, Action::FinishLibrarySelection);
    }
    settle(&mut game);
    assert_eq!(game.object_view(available).zone, Zone::Hand);
    cast(&mut game, available, None);
    pass_pair(&mut game);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(unrelated),
        },
    );
    for card in [battle, forest] {
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(card),
            },
        );
    }
    finish_target_selection(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(battle).zone, Zone::Hand);
    assert_eq!(game.object_view(forest).zone, Zone::Hand);
}

#[test]
fn urabrask_requires_three_qualified_casts_and_returns_as_a_saga_that_damages_a_group() {
    let mut game = scenario(ACTIVE);
    let source = put(&mut game, ACTIVE, "Urabrask", Zone::Battlefield);
    let own = put(&mut game, ACTIVE, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut game, ACTIVE.other(), "Hill Giant", Zone::Battlefield);
    let opponent = Target::Player(ACTIVE.other());
    let attempt = Action::AnnounceActivate {
        card: source,
        ability: 0,
        counter_payment: Counters::default(),
    };
    assert!(game.keywords(source).contains(Keywords::FIRST_STRIKE));
    for _ in 0..3 {
        reject(&mut game, attempt.clone());
        let shock = put(&mut game, ACTIVE, "Shock", Zone::Hand);
        cast(&mut game, shock, Some(opponent));
        act(&mut game, Action::ChooseTarget { target: opponent });
        settle(&mut game);
    }
    assert_eq!(game.state.players[ACTIVE.index()].mana[3], 8);
    let original = game.object_ref(source);
    activate(&mut game, source, None);
    pass_pair(&mut game);
    act(&mut game, Action::ChooseTarget { target: opponent });
    settle(&mut game);
    assert_ne!(game.object_ref(source), original);
    assert_eq!(game.object_view(source).name, "The Great Work");
    assert_eq!(game.counter_count(source, CounterKind::Lore), 1);
    assert_eq!(game.object_view(enemy).zone, Zone::Graveyard);
    assert_eq!(game.object_view(own).zone, Zone::Battlefield);
    assert_eq!(game.state.players[ACTIVE.other().index()].life, 8);
}

#[test]
fn scrappy_bruiser_returns_only_the_exact_attacker_and_keeps_its_delayed_trigger_after_departure() {
    let mut game = scenario(ACTIVE);
    let bruiser = put(&mut game, ACTIVE, "Scrappy Bruiser", Zone::Battlefield);
    let ally = put(&mut game, ACTIVE, "Bear Cub", Zone::Battlefield);
    let idle = put(&mut game, ACTIVE, "Hill Giant", Zone::Battlefield);
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    for card in [bruiser, ally] {
        act(&mut game, Action::Attack { card });
    }
    act(&mut game, Action::FinishAttackers);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(idle),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(ally),
        },
    );
    finish_target_selection(&mut game);
    settle(&mut game);
    assert_eq!(stats(&game, ally), (4, 2));
    assert!(game.keywords(ally).contains(Keywords::TRAMPLE));

    let mut new_incarnation = game.clone();
    new_incarnation.move_object(ally, Zone::Exile);
    new_incarnation.move_object(ally, Zone::Battlefield);
    game.move_object(bruiser, Zone::Graveyard);
    advance_to_next_turn(&mut game);
    assert_eq!(game.object_view(ally).zone, Zone::Hand);
    advance_to_next_turn(&mut new_incarnation);
    assert_eq!(new_incarnation.object_view(ally).zone, Zone::Battlefield);
}

#[test]
fn carapace_cast_and_cycling_are_distinct_ways_to_use_the_same_card() {
    let mut game = scenario(ACTIVE);
    let shell = put(&mut game, ACTIVE, "Crystal Carapace", Zone::Hand);
    let bear = put(&mut game, ACTIVE, "Bear Cub", Zone::Battlefield);
    let top = put(&mut game, ACTIVE, "Island", Zone::Library);
    let mut cycled = game.clone();
    cycled.state.players[ACTIVE.index()].mana = [0, 0, 0, 0, 0, 2];
    activate(&mut cycled, shell, None);
    assert_eq!(cycled.object_view(shell).zone, Zone::Graveyard);
    settle(&mut cycled);
    assert_eq!(cycled.object_view(top).zone, Zone::Hand);
    assert_eq!(stats(&cycled, bear), (2, 2));

    cast(&mut game, shell, Some(Target::Card(bear)));
    settle(&mut game);
    assert_eq!(
        game.object_view(shell).attached_to,
        Some(game.object_ref(bear))
    );
    assert_eq!(stats(&game, bear), (5, 5));
    assert_eq!(game.object_view(top).zone, Zone::Library);
}

#[test]
fn sailback_can_choose_a_same_turn_attack_or_destroy_an_enchantment() {
    let mut game = scenario(ACTIVE);
    let source = put(&mut game, ACTIVE, "Ravenous Sailback", Zone::Hand);
    let enchantment = put(
        &mut game,
        ACTIVE.other(),
        "Tribute to the World Tree",
        Zone::Battlefield,
    );
    cast(&mut game, source, None);
    pass_pair(&mut game);
    for mode in [0, 1] {
        let mut branch = game.clone();
        act(&mut branch, Action::ChooseMode { mode });
        if mode == 1 {
            act(
                &mut branch,
                Action::ChooseTarget {
                    target: Target::Card(enchantment),
                },
            );
        }
        settle(&mut branch);
        assert_eq!(branch.keywords(source).contains(Keywords::HASTE), mode == 0);
        assert_eq!(
            branch.object_view(enchantment).zone,
            if mode == 0 {
                Zone::Battlefield
            } else {
                Zone::Graveyard
            }
        );
    }
}

#[test]
fn great_work_produces_treasures_then_grants_casting_after_it_returns_to_urabrask() {
    let mut game = scenario(ACTIVE);
    let saga = put(&mut game, ACTIVE, "The Great Work", Zone::Battlefield);
    let threat = put(&mut game, ACTIVE.other(), "Shock", Zone::Graveyard);
    let nonspell = put(&mut game, ACTIVE.other(), "Hill Giant", Zone::Graveyard);
    game.add_counter(saga, CounterKind::Lore, 1);
    game.begin_step(Step::Main1);
    game.prepare_triggers();
    settle(&mut game);
    assert_eq!(game.counter_count(saga, CounterKind::Lore), 2);
    assert_eq!(
        game.state
            .objects
            .iter()
            .filter(|object| {
                object.card == Card::from_catalogue_id(5302) && object.zone == Zone::Battlefield
            })
            .count(),
        3
    );

    let old = game.object_ref(saga);
    game.begin_step(Step::Main1);
    game.prepare_triggers();
    settle(&mut game);
    assert_ne!(game.object_ref(saga), old);
    assert_eq!(game.object_view(saga).name, "Urabrask");
    let view = game.observe(ACTIVE);
    let permission = view.paid_graveyard_cast_permissions[0].id;
    let spell = |game: &Game, card| Action::AnnounceGraveyardPaid {
        object: game.object_ref(card),
        permission,
        face: CastFace::Normal,
        method: CastMethod::Normal,
        flash_surcharge: false,
    };
    let illegal = spell(&game, nonspell);
    reject(&mut game, illegal);
    let cast = spell(&game, threat);
    act(&mut game, cast);
    let target = Target::Player(ACTIVE.other());
    act(&mut game, Action::ChooseTarget { target });
    pay(&mut game);
    act(&mut game, Action::ChooseTarget { target });
    settle(&mut game);
    assert_eq!(game.object_view(threat).zone, Zone::Exile);
    assert_eq!(game.object_view(threat).owner, ACTIVE.other());
    assert_eq!(game.state.players[ACTIVE.other().index()].life, 17);
}

#[test]
fn grand_evolution_mills_and_deploys_two_creatures_then_retains_fight_after_blinking() {
    let mut game = scenario(ACTIVE);
    let front = put(&mut game, ACTIVE, "Vorinclex", Zone::Battlefield);
    let first = put(&mut game, ACTIVE, "Hill Giant", Zone::Library);
    let second = put(&mut game, ACTIVE, "Bear Cub", Zone::Library);
    let foe = put(&mut game, ACTIVE.other(), "Bear Cub", Zone::Battlefield);
    let old = game.object_ref(front);
    activate(&mut game, front, None);
    pass_pair(&mut game);
    pass_pair(&mut game);
    for card in [first, second] {
        let object = game.object_ref(card);
        act(&mut game, Action::SelectMilled { object });
    }
    if game
        .legal_actions()
        .contains(&Action::FinishMilledSelection)
    {
        act(&mut game, Action::FinishMilledSelection);
    }
    settle(&mut game);
    assert_eq!(game.object_view(first).zone, Zone::Battlefield);
    assert_eq!(game.object_view(second).zone, Zone::Battlefield);
    assert_ne!(game.object_ref(front), old);
    assert_eq!(game.object_view(front).name, "The Grand Evolution");

    game.add_counter(front, CounterKind::Lore, 1);
    game.begin_step(Step::Main1);
    game.prepare_triggers();
    pass_pair(&mut game);
    pass_pair(&mut game);
    if game.legal_actions().contains(&Action::FinishSearch) {
        act(&mut game, Action::FinishSearch);
    }
    settle(&mut game);
    assert_eq!(game.object_view(front).name, "Vorinclex");
    let object = game.object_ref(first);
    let rows = game.observe(ACTIVE).self_granted_abilities.unwrap();
    let grant = rows.iter().find(|grant| grant.recipient == object).unwrap();
    assert!(
        rows.iter()
            .all(|grant| grant.recipient != game.object_ref(front))
    );
    act(
        &mut game,
        Action::AnnounceSelfGrantedAbility {
            source: object,
            grant_timestamp: grant.timestamp,
            counter_payment: Counters::default(),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(foe),
        },
    );
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(foe).zone, Zone::Graveyard);
    assert_eq!(game.object_view(first).damage, 2);
}

#[test]
fn ozolith_increases_its_own_placement_once_and_can_cycle_instead() {
    let mut game = scenario(ACTIVE);
    let artifact = put(
        &mut game,
        ACTIVE,
        "Ozolith, the Shattered Spire",
        Zone::Hand,
    );
    let creature = put(&mut game, ACTIVE, "Gingerbrute", Zone::Battlefield);
    let land = put(&mut game, ACTIVE, "Island", Zone::Library);
    let mut cycled = game.clone();
    act(
        &mut cycled,
        Action::AnnounceActivate {
            card: artifact,
            ability: 1,
            counter_payment: Counters::default(),
        },
    );
    pay(&mut cycled);
    assert_eq!(cycled.object_view(artifact).zone, Zone::Graveyard);
    settle(&mut cycled);
    assert_eq!(cycled.object_view(land).zone, Zone::Hand);

    cast(&mut game, artifact, None);
    settle(&mut game);
    activate(&mut game, artifact, Some(Target::Card(creature)));
    settle(&mut game);
    assert!(game.object_view(artifact).tapped);
    assert_eq!(game.counter_count(creature, CounterKind::PlusOne), 2);
    assert_eq!(stats(&game, creature), (3, 3));

    let incubate = put(&mut game, ACTIVE, "Glistening Dawn", Zone::Hand);
    put(&mut game, ACTIVE, "Forest", Zone::Battlefield);
    cast(&mut game, incubate, None);
    settle(&mut game);
    let tokens: Vec<_> = game
        .state
        .objects
        .iter()
        .enumerate()
        .filter(|(_, object)| {
            object.zone == Zone::Battlefield && object.card == Card::from_catalogue_id(6068)
        })
        .map(|(id, _)| id as CardId)
        .collect();
    assert_eq!(tokens.len(), 2);
    for token in tokens {
        assert_eq!(game.counter_count(token, CounterKind::PlusOne), 2);
    }
}

#[test]
fn zendikar_searches_for_two_tapped_basics_and_its_back_face_is_a_land_only_on_the_battlefield() {
    let mut game = scenario(ACTIVE);
    let siege = put(&mut game, ACTIVE, "Invasion of Zendikar", Zone::Hand);
    let burn = put(&mut game, ACTIVE, "Stoke the Flames", Zone::Hand);
    let forest = put(&mut game, ACTIVE, "Forest", Zone::Library);
    let island = put(&mut game, ACTIVE, "Island", Zone::Library);
    let portico = put(&mut game, ACTIVE, "Lush Portico", Zone::Library);
    cast(&mut game, siege, None);
    pass_pair(&mut game);
    pass_pair(&mut game);
    reject(&mut game, Action::ChooseSearch { card: portico });
    for card in [forest, island] {
        act(&mut game, Action::ChooseSearch { card });
    }
    if game.legal_actions().contains(&Action::FinishSearch) {
        act(&mut game, Action::FinishSearch);
    }
    settle(&mut game);
    for card in [forest, island] {
        assert_eq!(game.object_view(card).zone, Zone::Battlefield);
        assert!(game.object_view(card).tapped);
    }
    assert_eq!(game.counter_count(siege, CounterKind::Defense), 3);

    cast(&mut game, burn, Some(Target::Card(siege)));
    pass_pair(&mut game);
    pass_pair(&mut game);
    let object = game.object_ref(siege);
    act(
        &mut game,
        Action::CastExiledDuringResolution {
            object,
            face: CastFace::Back,
        },
    );
    pay(&mut game);
    if game
        .legal_actions()
        .contains(&Action::FinishResolutionCasts)
    {
        act(&mut game, Action::FinishResolutionCasts);
    }
    assert_eq!(game.object_view(siege).zone, Zone::Stack);
    assert_eq!(game.object_view(siege).kinds, 1);
    settle(&mut game);
    assert_eq!(game.object_view(siege).kinds, 3);
    assert_eq!(stats(&game, siege), (4, 4));
    assert!(
        game.keywords(siege)
            .contains(Keywords::VIGILANCE.union(Keywords::HASTE))
    );
    game.state.players[ACTIVE.index()].mana = [0; 6];
    choose(&mut game, |action| {
        matches!(action, Action::ActivateMana {
        card, production: [0, 1, 0, 0, 0, 0], ..
    } if *card == siege)
    });
    assert_eq!(game.state.players[ACTIVE.index()].mana, [0, 1, 0, 0, 0, 0]);
    assert!(game.object_view(siege).tapped);
}

#[test]
fn tandem_takedown_boosts_then_batches_both_distinct_creatures_damage_to_a_battle() {
    let mut game = scenario(ACTIVE);
    let first = put(&mut game, ACTIVE, "Bear Cub", Zone::Battlefield);
    let second = put(&mut game, ACTIVE, "Hill Giant", Zone::Battlefield);
    let spell = put(&mut game, ACTIVE, "Tandem Takedown", Zone::Hand);
    let battle = put(&mut game, ACTIVE, "@fixture/siege-front", Zone::Battlefield);
    game.add_counter(battle, CounterKind::Defense, 10);
    let object = game.object_ref(battle);
    game.set_battle_protector(object, ACTIVE.other());
    act(&mut game, Action::AnnounceCast { card: spell });
    for card in [first, second] {
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(card),
            },
        );
    }
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(first),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(battle),
        },
    );
    finish_target_selection(&mut game);
    pay(&mut game);
    let mut removed = game.clone();
    removed.move_object(second, Zone::Exile);
    settle(&mut removed);
    assert_eq!(removed.counter_count(battle, CounterKind::Defense), 7);
    settle(&mut game);
    assert_eq!(game.counter_count(battle, CounterKind::Defense), 3);
    assert_eq!(stats(&game, first), (3, 2));
    assert_eq!(stats(&game, second), (4, 3));
}

fn begin_mom_attackers(game: &mut Game) {
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
}

fn cast_mom_siege_back_after_damage(game: &mut Game, siege: CardId) {
    pass_pair(game);
    pass_pair(game);
    let object = game.object_ref(siege);
    act(
        game,
        Action::CastExiledDuringResolution {
            object,
            face: CastFace::Back,
        },
    );
    pay(game);
    if game
        .legal_actions()
        .contains(&Action::FinishResolutionCasts)
    {
        act(game, Action::FinishResolutionCasts);
    }
    settle(game);
}

fn shatter_mom_siege(game: &mut Game, siege: CardId) {
    let spell = put(game, ACTIVE, "Shatter the Source", Zone::Hand);
    act(game, Action::AnnounceCast { card: spell });
    act(game, Action::ChooseMode { mode: 0 });
    act(
        game,
        Action::ChooseTarget {
            target: Target::Card(siege),
        },
    );
    finish_target_selection(game);
    pay(game);
    cast_mom_siege_back_after_damage(game, siege);
}

#[test]
fn ikoria_searches_either_zone_with_paid_x_and_zilortha_bypasses_a_block_for_a_nonhuman() {
    let mut game = scenario(ACTIVE);
    let siege = put(&mut game, ACTIVE, "Invasion of Ikoria", Zone::Hand);
    let public = put(&mut game, ACTIVE, "Bear Cub", Zone::Graveyard);
    let human = put(&mut game, ACTIVE, "Novice Inspector", Zone::Graveyard);
    let private = put(&mut game, ACTIVE, "Gingerbrute", Zone::Library);
    let expensive = put(&mut game, ACTIVE, "Hill Giant", Zone::Library);
    let blocker = put(&mut game, ACTIVE.other(), "Bear Cub", Zone::Battlefield);
    let original_library = game.state.players[ACTIVE.index()].library.clone();

    act(&mut game, Action::AnnounceCast { card: siege });
    act(&mut game, Action::ChooseX { value: 2 });
    pay(&mut game);
    pass_pair(&mut game);
    assert_eq!(game.counter_count(siege, CounterKind::Defense), 6);
    pass_pair(&mut game);

    let mut grave = game.clone();
    act(
        &mut grave,
        Action::ChooseSearchZones {
            library: false,
            graveyard: true,
        },
    );
    assert_eq!(
        grave
            .observe(ACTIVE)
            .zone_search
            .unwrap()
            .maximum_mana_value,
        2
    );
    reject(&mut grave, Action::ChooseSearch { card: human });
    reject(&mut grave, Action::ChooseSearch { card: private });
    act(&mut grave, Action::ChooseSearch { card: public });
    act(&mut grave, Action::FinishSearch);
    settle(&mut grave);
    assert_eq!(grave.object_view(public).zone, Zone::Battlefield);
    assert_eq!(
        grave.state.players[ACTIVE.index()].library,
        original_library
    );

    act(
        &mut game,
        Action::ChooseSearchZones {
            library: true,
            graveyard: false,
        },
    );
    reject(&mut game, Action::ChooseSearch { card: expensive });
    act(&mut game, Action::ChooseSearch { card: private });
    act(&mut game, Action::FinishSearch);
    settle(&mut game);
    assert_eq!(game.object_view(private).zone, Zone::Battlefield);
    shatter_mom_siege(&mut game, siege);
    assert_eq!(game.object_view(siege).name, "Zilortha, Apex of Ikoria");
    assert!(game.keywords(siege).contains(Keywords::REACH));

    begin_mom_attackers(&mut game);
    act(&mut game, Action::Attack { card: private });
    act(&mut game, Action::FinishAttackers);
    pass_pair(&mut game);
    act(
        &mut game,
        Action::Block {
            blocker,
            attacker: private,
        },
    );
    act(&mut game, Action::FinishBlockers);
    pass_pair(&mut game);
    let source = game.object_ref(private);
    act(
        &mut game,
        Action::ChooseDamageAsUnblocked {
            source,
            accept: true,
        },
    );
    assert_eq!(game.state.players[ACTIVE.other().index()].life, 19);
    assert_eq!(game.object_view(blocker).damage, 0);
}

#[test]
fn mercadia_rummages_and_kyren_uses_a_discard_cost_to_make_and_boost_elementals() {
    let mut game = scenario(ACTIVE);
    let siege = put(&mut game, ACTIVE, "Invasion of Mercadia", Zone::Hand);
    let discard = put(&mut game, ACTIVE, "Forest", Zone::Hand);
    let other_discard = put(&mut game, ACTIVE, "Plains", Zone::Hand);
    let first_draw = put(&mut game, ACTIVE, "Island", Zone::Library);
    let second_draw = put(&mut game, ACTIVE, "Mountain", Zone::Library);
    let burn = put(&mut game, ACTIVE, "Stoke the Flames", Zone::Hand);
    cast(&mut game, siege, None);
    pass_pair(&mut game);
    pass_pair(&mut game);
    act(&mut game, Action::Discard { card: discard });
    settle(&mut game);
    assert_eq!(game.object_view(discard).zone, Zone::Graveyard);
    for card in [first_draw, second_draw] {
        assert_eq!(game.object_view(card).zone, Zone::Hand);
    }

    cast(&mut game, burn, Some(Target::Card(siege)));
    cast_mom_siege_back_after_damage(&mut game, siege);
    assert_eq!(game.object_view(siege).name, "Kyren Flamewright");
    game.state.objects[siege as usize].summoning_sick = false;
    act(
        &mut game,
        Action::AnnounceActivate {
            card: siege,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    let object = game.object_ref(other_discard);
    act(&mut game, Action::ChooseAdditionalCost { object });
    pay(&mut game);
    assert_eq!(game.object_view(other_discard).zone, Zone::Graveyard);
    assert!(game.object_view(siege).tapped);
    settle(&mut game);
    let elementals: Vec<_> = game
        .state
        .objects
        .iter()
        .enumerate()
        .filter(|(_, object)| {
            object.zone == Zone::Battlefield && object.card == Card::from_catalogue_id(6071)
        })
        .map(|(id, _)| id as CardId)
        .collect();
    assert_eq!(elementals.len(), 2);
    for token in elementals {
        assert_eq!(stats(&game, token), (2, 1));
        assert!(game.keywords(token).contains(Keywords::HASTE));
    }
    assert_eq!(stats(&game, siege), (4, 3));
}

#[test]
fn regatha_damages_two_groups_and_its_disciples_amplify_noncreature_damage() {
    let mut game = scenario(ACTIVE);
    let siege = put(&mut game, ACTIVE, "Invasion of Regatha", Zone::Hand);
    let bear = put(&mut game, ACTIVE.other(), "Bear Cub", Zone::Battlefield);
    let shock = put(&mut game, ACTIVE, "Shock", Zone::Hand);
    cast(&mut game, siege, None);
    pass_pair(&mut game);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(siege),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(ACTIVE.other()),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(bear),
        },
    );
    finish_target_selection(&mut game);
    settle(&mut game);
    assert_eq!(game.state.players[ACTIVE.other().index()].life, 16);
    assert_eq!(game.object_view(bear).damage, 1);

    shatter_mom_siege(&mut game, siege);
    assert_eq!(game.object_view(siege).name, "Disciples of the Inferno");
    cast(&mut game, shock, Some(Target::Player(ACTIVE.other())));
    settle(&mut game);
    assert_eq!(stats(&game, siege), (5, 5));
    assert_eq!(game.state.players[ACTIVE.other().index()].life, 12);
}

#[test]
fn depthguard_can_attack_at_five_or_more_power_and_retains_defender() {
    let mut game = scenario(ACTIVE);
    let guard = put(&mut game, ACTIVE, "Karsus Depthguard", Zone::Battlefield);
    let boost = put(&mut game, ACTIVE, "Arachnoid Adaptation", Zone::Hand);
    let attack = Action::Attack { card: guard };
    let mut base = game.clone();
    begin_mom_attackers(&mut base);
    reject(&mut base, attack.clone());
    cast(&mut game, boost, Some(Target::Card(guard)));
    settle(&mut game);
    assert_eq!(stats(&game, guard), (6, 5));
    assert!(game.keywords(guard).contains(Keywords::DEFENDER));
    begin_mom_attackers(&mut game);
    act(&mut game, attack);
    act(&mut game, Action::FinishAttackers);
    assert!(game.object_view(guard).tapped);
}

#[test]
fn onakke_javelineer_hits_players_and_battles_but_cannot_target_a_creature() {
    let mut game = scenario(ACTIVE);
    let source = put(&mut game, ACTIVE, "Onakke Javelineer", Zone::Battlefield);
    let battle = put(&mut game, ACTIVE, "@fixture/siege-front", Zone::Battlefield);
    let creature = put(&mut game, ACTIVE.other(), "Bear Cub", Zone::Battlefield);
    game.add_counter(battle, CounterKind::Defense, 5);
    let object = game.object_ref(battle);
    game.set_battle_protector(object, ACTIVE.other());
    assert_eq!(stats(&game, source), (5, 4));
    assert!(game.keywords(source).contains(Keywords::REACH));

    act(
        &mut game,
        Action::AnnounceActivate {
            card: source,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(creature),
        },
    );
    for target in [Target::Card(battle), Target::Player(ACTIVE.other())] {
        let mut branch = game.clone();
        act(&mut branch, Action::ChooseTarget { target });
        finish_target_selection(&mut branch);
        pay(&mut branch);
        settle(&mut branch);
        assert!(branch.object_view(source).tapped);
        let battle_hit = target == Target::Card(battle);
        assert_eq!(
            branch.counter_count(battle, CounterKind::Defense),
            if battle_hit { 3 } else { 5 }
        );
        assert_eq!(
            branch.state.players[ACTIVE.other().index()].life,
            if battle_hit { 20 } else { 18 }
        );
    }
}

#[test]
fn raptor_amplifies_its_combat_hit_and_sends_that_amount_to_the_damaged_players_protected_battle() {
    let mut game = scenario(ACTIVE);
    let raptor = put(&mut game, ACTIVE, "Rampaging Raptor", Zone::Hand);
    let correct = put(&mut game, ACTIVE, "@fixture/siege-front", Zone::Battlefield);
    let wrong = put(
        &mut game,
        ACTIVE.other(),
        "@fixture/siege-front",
        Zone::Battlefield,
    );
    for (siege, protector) in [(correct, ACTIVE.other()), (wrong, ACTIVE)] {
        game.add_counter(siege, CounterKind::Defense, 9);
        let object = game.object_ref(siege);
        game.set_battle_protector(object, protector);
    }
    cast(&mut game, raptor, None);
    settle(&mut game);
    activate(&mut game, raptor, None);
    settle(&mut game);
    assert_eq!(stats(&game, raptor), (6, 4));
    assert!(game.keywords(raptor).contains(Keywords::TRAMPLE));

    begin_mom_attackers(&mut game);
    act(&mut game, Action::Attack { card: raptor });
    act(&mut game, Action::FinishAttackers);
    pass_pair(&mut game);
    act(&mut game, Action::FinishBlockers);
    pass_pair(&mut game);
    assert_eq!(game.state.players[ACTIVE.other().index()].life, 14);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(wrong),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(correct),
        },
    );
    settle(&mut game);
    assert_eq!(game.counter_count(correct, CounterKind::Defense), 3);
    assert_eq!(game.counter_count(wrong, CounterKind::Defense), 9);
}

#[test]
fn redcap_lends_first_strike_and_historian_lends_haste_to_a_different_creature() {
    let mut game = scenario(ACTIVE);
    let heel = put(&mut game, ACTIVE, "Redcap Heelslasher", Zone::Hand);
    let historian = put(&mut game, ACTIVE, "Trailblazing Historian", Zone::Hand);
    let ally = put(&mut game, ACTIVE, "Bear Cub", Zone::Battlefield);
    cast(&mut game, heel, None);
    pass_pair(&mut game);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(ally),
        },
    );
    settle(&mut game);
    assert_eq!(game.counter_count(ally, CounterKind::PlusOne), 1);
    assert!(game.keywords(ally).contains(Keywords::FIRST_STRIKE));
    assert!(game.keywords(heel).contains(Keywords::FIRST_STRIKE));

    cast(&mut game, historian, None);
    settle(&mut game);
    assert!(game.keywords(historian).contains(Keywords::HASTE));
    act(
        &mut game,
        Action::AnnounceActivate {
            card: historian,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(historian),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(heel),
        },
    );
    finish_target_selection(&mut game);
    pay(&mut game);
    settle(&mut game);
    assert!(game.object_view(historian).tapped);
    assert!(game.keywords(heel).contains(Keywords::HASTE));
    let mut same_turn = game.clone();
    begin_mom_attackers(&mut same_turn);
    act(&mut same_turn, Action::Attack { card: heel });
    advance_to_next_turn(&mut game);
    assert_eq!(game.counter_count(ally, CounterKind::PlusOne), 1);
    assert!(!game.keywords(ally).contains(Keywords::FIRST_STRIKE));
    assert!(!game.keywords(heel).contains(Keywords::HASTE));
}

#[test]
fn frontliner_and_slasher_change_their_stats_when_declared_against_a_battle() {
    let mut game = scenario(ACTIVE);
    let frontliner = put(&mut game, ACTIVE, "Thrashing Frontliner", Zone::Battlefield);
    let slasher = put(&mut game, ACTIVE, "War-Trained Slasher", Zone::Battlefield);
    let boost = put(&mut game, ACTIVE, "Arachnoid Adaptation", Zone::Hand);
    let battle = put(&mut game, ACTIVE, "@fixture/siege-front", Zone::Battlefield);
    game.add_counter(battle, CounterKind::Defense, 20);
    let defender = game.object_ref(battle);
    game.set_battle_protector(defender, ACTIVE.other());
    cast(&mut game, boost, Some(Target::Card(slasher)));
    settle(&mut game);
    begin_mom_attackers(&mut game);

    for (card, starting, after, keywords) in [
        (frontliner, (2, 2), (3, 3), Keywords::TRAMPLE),
        (slasher, (6, 5), (12, 5), Keywords::MENACE),
    ] {
        let mut creature = game.clone();
        act(&mut creature, Action::Attack { card });
        act(&mut creature, Action::FinishAttackers);
        settle(&mut creature);
        assert_eq!(stats(&creature, card), starting);

        let mut siege = game.clone();
        act(&mut siege, Action::AttackBattle { card, defender });
        act(&mut siege, Action::FinishAttackers);
        settle(&mut siege);
        assert_eq!(stats(&siege, card), after);
        assert!(siege.keywords(card).contains(keywords));
    }
}

#[test]
fn atraxas_fall_destroys_each_of_its_four_permanent_categories() {
    let mut game = scenario(ACTIVE);
    let spell = put(&mut game, ACTIVE, "Atraxa's Fall", Zone::Hand);
    let artifact = put(&mut game, ACTIVE.other(), "Short Bow", Zone::Battlefield);
    let flyer = put(&mut game, ACTIVE.other(), "Serra Angel", Zone::Battlefield);
    let enchantment = put(
        &mut game,
        ACTIVE.other(),
        "Tribute to the World Tree",
        Zone::Battlefield,
    );
    let ground = put(&mut game, ACTIVE.other(), "Bear Cub", Zone::Battlefield);
    let battle = put(&mut game, ACTIVE, "@fixture/siege-front", Zone::Battlefield);
    game.add_counter(battle, CounterKind::Defense, 4);
    let object = game.object_ref(battle);
    game.set_battle_protector(object, ACTIVE.other());
    act(&mut game, Action::AnnounceCast { card: spell });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(ground),
        },
    );
    for card in [artifact, flyer, enchantment, battle] {
        let mut branch = game.clone();
        act(
            &mut branch,
            Action::ChooseTarget {
                target: Target::Card(card),
            },
        );
        finish_target_selection(&mut branch);
        pay(&mut branch);
        settle(&mut branch);
        assert_eq!(branch.object_view(card).zone, Zone::Graveyard);
        assert_eq!(branch.object_view(ground).zone, Zone::Battlefield);
    }
}

#[test]
fn blighted_burgeoning_incubates_and_adds_chosen_mana_for_the_enchanted_lands_controller() {
    let mut game = scenario(ACTIVE);
    let aura = put(&mut game, ACTIVE, "Blighted Burgeoning", Zone::Hand);
    let land = put(&mut game, ACTIVE.other(), "Forest", Zone::Battlefield);
    cast(&mut game, aura, Some(Target::Card(land)));
    settle(&mut game);
    assert_eq!(
        game.object_view(aura).attached_to,
        Some(game.object_ref(land))
    );
    let token = game
        .state
        .objects
        .iter()
        .position(|object| {
            object.card == Card::from_catalogue_id(6068) && object.zone == Zone::Battlefield
        })
        .unwrap() as CardId;
    assert_eq!(game.object_view(token).controller, ACTIVE);
    assert_eq!(game.counter_count(token, CounterKind::PlusOne), 2);

    act(&mut game, Action::Pass);
    let opponent = ACTIVE.other();
    assert_eq!(game.actor(), Some(opponent));
    game.state.players[opponent.index()].mana = [0; 6];
    let before = game.state.players[ACTIVE.index()].mana;
    act(&mut game, Action::TapMana { card: land });
    reject(
        &mut game,
        Action::ChooseMana {
            production: [0, 0, 0, 0, 0, 1],
        },
    );
    act(
        &mut game,
        Action::ChooseMana {
            production: [0, 1, 0, 0, 0, 0],
        },
    );
    assert_eq!(
        game.state.players[opponent.index()].mana,
        [0, 1, 0, 0, 1, 0]
    );
    assert_eq!(game.state.players[ACTIVE.index()].mana, before);
}

#[test]
fn herdbeast_can_pay_mana_or_life_and_hermit_transform_lends_other_creatures_base_stats() {
    let mut game = scenario(ACTIVE);
    let beast = put(&mut game, ACTIVE, "Bonded Herdbeast", Zone::Battlefield);
    let regisaur = put(&mut game, ACTIVE, "Gnottvold Hermit", Zone::Battlefield);
    let ally = put(&mut game, ACTIVE, "Bear Cub", Zone::Battlefield);
    game.add_counter(ally, CounterKind::PlusOne, 1);
    let beast_object = game.object_ref(beast);
    assert_eq!(stats(&game, beast), (4, 5));
    for route in [
        ActivationCostRoute::Printed,
        ActivationCostRoute::PhyrexianLife,
    ] {
        let mut branch = game.clone();
        branch.state.players[ACTIVE.index()].mana = [0, 0, 0, 1, 0, 4];
        transform_with(&mut branch, beast, route);
        settle(&mut branch);
        assert_eq!(branch.object_ref(beast), beast_object);
        assert_eq!(branch.object_view(beast).name, "Plated Kilnbeast");
        assert_eq!(stats(&branch, beast), (7, 5));
        assert!(branch.keywords(beast).contains(Keywords::MENACE));
        assert_eq!(
            branch.state.players[ACTIVE.index()].life,
            if route == ActivationCostRoute::Printed {
                20
            } else {
                18
            }
        );
    }

    let hermit_object = game.object_ref(regisaur);
    transform_with(&mut game, regisaur, ActivationCostRoute::Printed);
    settle(&mut game);
    assert_eq!(game.object_ref(regisaur), hermit_object);
    assert_eq!(game.object_view(regisaur).name, "Chrome Host Hulk");
    begin_mom_attackers(&mut game);
    act(&mut game, Action::Attack { card: regisaur });
    act(&mut game, Action::FinishAttackers);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(regisaur),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(ally),
        },
    );
    finish_target_selection(&mut game);
    settle(&mut game);
    assert_eq!(stats(&game, ally), (6, 6));
    assert_eq!(stats(&game, regisaur), (5, 5));
}

#[test]
fn chomping_kavu_lends_its_blocker_restriction_to_the_backed_up_creature() {
    let mut game = scenario(ACTIVE);
    let kavu = put(&mut game, ACTIVE, "Chomping Kavu", Zone::Hand);
    let attacker = put(&mut game, ACTIVE, "Bear Cub", Zone::Battlefield);
    let small = put(&mut game, ACTIVE.other(), "Bear Cub", Zone::Battlefield);
    let large = put(&mut game, ACTIVE.other(), "Hill Giant", Zone::Battlefield);
    cast(&mut game, kavu, None);
    pass_pair(&mut game);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(attacker),
        },
    );
    settle(&mut game);
    assert_eq!(game.counter_count(attacker, CounterKind::PlusOne), 1);
    assert!(
        game.keywords(kavu)
            .contains(Keywords::NO_POWER_LE_TWO_BLOCKERS)
    );
    begin_mom_attackers(&mut game);
    act(&mut game, Action::Attack { card: attacker });
    act(&mut game, Action::FinishAttackers);
    pass_pair(&mut game);
    reject(
        &mut game,
        Action::Block {
            blocker: small,
            attacker,
        },
    );
    act(
        &mut game,
        Action::Block {
            blocker: large,
            attacker,
        },
    );
    act(&mut game, Action::FinishBlockers);
}

#[test]
fn wayfinder_can_return_the_land_it_just_surveilled_to_the_graveyard() {
    let mut game = scenario(ACTIVE);
    let scout = put(&mut game, ACTIVE, "Deeproot Wayfinder", Zone::Battlefield);
    let land = put(&mut game, ACTIVE, "Island", Zone::Library);
    let creature = put(&mut game, ACTIVE, "Bear Cub", Zone::Graveyard);
    begin_mom_attackers(&mut game);
    act(&mut game, Action::Attack { card: scout });
    act(&mut game, Action::FinishAttackers);
    pass_pair(&mut game);
    act(&mut game, Action::FinishBlockers);
    pass_pair(&mut game);
    pass_pair(&mut game);
    act(
        &mut game,
        Action::ArrangeLibrary {
            card: land,
            destination: LibraryDestination::Graveyard,
        },
    );
    assert_eq!(game.object_view(land).zone, Zone::Graveyard);
    let mut decline = game.clone();
    act(&mut decline, Action::ChooseOptional { accept: false });
    settle(&mut decline);
    assert_eq!(decline.object_view(land).zone, Zone::Graveyard);

    act(&mut game, Action::ChooseOptional { accept: true });
    let invalid = game.object_ref(creature);
    reject(&mut game, Action::SelectLand { object: invalid });
    let object = game.object_ref(land);
    act(&mut game, Action::SelectLand { object });
    settle(&mut game);
    assert_eq!(game.object_view(land).zone, Zone::Battlefield);
    assert!(game.object_view(land).tapped);
}

#[test]
fn counter_replacement_orders_index_each_already_applied_kami_once() {
    for n in [8, 48] {
        let mut game = scenario(ACTIVE);
        let kamis: Vec<_> = (0..n)
            .map(|_| {
                put(
                    &mut game,
                    ACTIVE,
                    "Kami of Whispered Hopes",
                    Zone::Battlefield,
                )
            })
            .collect();
        let spell = put(&mut game, ACTIVE, "Snakeskin Veil", Zone::Hand);
        cast(&mut game, spell, Some(Target::Card(kamis[0])));
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        let effects: Vec<_> = kamis
            .iter()
            .map(|&id| Action::ChooseReplacement {
                source: game.object_ref(id),
                ability: 0,
            })
            .collect();
        for choice in &effects[..n / 2] {
            act(&mut game, choice.clone());
        }
        Game::take_membership_work();
        let actions = game.legal_actions();
        let (entries, lookups) = Game::take_membership_work();
        assert_eq!(&actions[1..], &effects[n / 2..]);
        assert!(
            (n / 2..=2 * n).contains(&entries) && (n..=3 * n).contains(&lookups),
            "{entries} inserts, {lookups} lookups"
        );
        reject(&mut game, effects[0].clone());
        for choice in &effects[n / 2..n - 1] {
            act(&mut game, choice.clone());
        }
        settle(&mut game);
        assert_eq!(
            game.counter_count(kamis[0], CounterKind::PlusOne),
            1 + n as u64
        );
    }
}

#[test]
fn kami_increases_an_incubators_entry_counters_and_taps_for_its_live_power_in_one_color() {
    let mut game = scenario(ACTIVE);
    let kami = put(
        &mut game,
        ACTIVE,
        "Kami of Whispered Hopes",
        Zone::Battlefield,
    );
    let incubate = put(&mut game, ACTIVE, "Converter Beast", Zone::Hand);
    let boost = put(&mut game, ACTIVE, "Arachnoid Adaptation", Zone::Hand);
    cast(&mut game, incubate, None);
    settle(&mut game);
    let token = game
        .state
        .objects
        .iter()
        .position(|object| {
            object.card == Card::from_catalogue_id(6068) && object.zone == Zone::Battlefield
        })
        .unwrap() as CardId;
    assert_eq!(game.counter_count(token, CounterKind::PlusOne), 6);

    cast(&mut game, boost, Some(Target::Card(kami)));
    settle(&mut game);
    assert_eq!(stats(&game, kami), (3, 3));
    game.state.players[ACTIVE.index()].mana = [0; 6];
    choose(&mut game, |action| {
        matches!(action, Action::ActivateMana {
        card, production: [0, 3, 0, 0, 0, 0], ..
    } if *card == kami)
    });
    assert_eq!(game.state.players[ACTIVE.index()].mana, [0, 3, 0, 0, 0, 0]);
    assert!(game.object_view(kami).tapped);
}

#[test]
fn moloch_can_flash_in_and_select_a_permanent_only_after_an_opposing_blue_or_black_cast() {
    for (spells_color, qualifies) in [("Divination", true), ("Ral's Reinforcements", false)] {
        let opponent = ACTIVE.other();
        let mut game = scenario(opponent);
        let source = put(&mut game, ACTIVE, "Sandstalker Moloch", Zone::Hand);
        let opposing = put(&mut game, opponent, spells_color, Zone::Hand);
        let battle = put(&mut game, ACTIVE, "@fixture/siege-front", Zone::Library);
        let instant = put(&mut game, ACTIVE, "Shock", Zone::Library);
        cast(&mut game, opposing, None);
        settle(&mut game);
        act(&mut game, Action::Pass);
        assert_eq!(game.actor(), Some(ACTIVE));
        cast(&mut game, source, None);
        pass_pair(&mut game);
        assert_eq!(game.object_view(source).zone, Zone::Battlefield);
        if qualifies {
            pass_pair(&mut game);
            assert!(game.observe(opponent).library_selection.is_none());
            reject(&mut game, Action::SelectLibrary { card: instant });
            act(&mut game, Action::SelectLibrary { card: battle });
            if game
                .legal_actions()
                .contains(&Action::FinishLibrarySelection)
            {
                act(&mut game, Action::FinishLibrarySelection);
            }
        }
        settle(&mut game);
        assert_eq!(
            game.object_view(battle).zone,
            if qualifies { Zone::Hand } else { Zone::Library }
        );
    }
}

#[test]
fn storm_distributes_four_counters_and_grants_vigilance_and_trample_even_to_untargeted_allies() {
    let mut game = scenario(ACTIVE);
    let spell = put(&mut game, ACTIVE, "Storm the Seedcore", Zone::Hand);
    let first = put(&mut game, ACTIVE, "Bear Cub", Zone::Battlefield);
    let second = put(&mut game, ACTIVE, "Hill Giant", Zone::Battlefield);
    let reserve = put(&mut game, ACTIVE, "Bear Cub", Zone::Battlefield);
    let opponent = put(&mut game, ACTIVE.other(), "Bear Cub", Zone::Battlefield);
    act(&mut game, Action::AnnounceCast { card: spell });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(opponent),
        },
    );
    for card in [first, second] {
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(card),
            },
        );
    }
    finish_target_selection(&mut game);
    reject(&mut game, Action::AllocateTargetAmount { amount: 0 });
    act(&mut game, Action::AllocateTargetAmount { amount: 1 });
    act(&mut game, Action::AllocateTargetAmount { amount: 3 });
    pay(&mut game);
    settle(&mut game);
    for (card, count) in [(first, 1), (second, 3), (reserve, 0)] {
        assert_eq!(game.counter_count(card, CounterKind::PlusOne), count);
        assert!(
            game.keywords(card)
                .contains(Keywords::VIGILANCE.union(Keywords::TRAMPLE))
        );
    }
    assert!(!game.keywords(opponent).contains(Keywords::VIGILANCE));
    assert!(!game.keywords(opponent).contains(Keywords::TRAMPLE));
}

#[test]
fn war_historian_remembers_attacking_a_battle_even_after_it_leaves_but_only_for_that_incarnation() {
    let mut game = scenario(ACTIVE);
    let historian = put(&mut game, ACTIVE, "War Historian", Zone::Battlefield);
    let battle = put(&mut game, ACTIVE, "@fixture/siege-front", Zone::Battlefield);
    game.add_counter(battle, CounterKind::Defense, 5);
    let defender = game.object_ref(battle);
    game.set_battle_protector(defender, ACTIVE.other());
    assert!(game.keywords(historian).contains(Keywords::REACH));
    assert!(!game.keywords(historian).contains(Keywords::INDESTRUCTIBLE));
    begin_mom_attackers(&mut game);

    let mut player = game.clone();
    act(&mut player, Action::Attack { card: historian });
    act(&mut player, Action::FinishAttackers);
    assert!(
        !player
            .keywords(historian)
            .contains(Keywords::INDESTRUCTIBLE)
    );

    act(
        &mut game,
        Action::AttackBattle {
            card: historian,
            defender,
        },
    );
    act(&mut game, Action::FinishAttackers);
    assert!(game.keywords(historian).contains(Keywords::INDESTRUCTIBLE));
    game.move_object(battle, Zone::Graveyard);
    assert!(game.keywords(historian).contains(Keywords::INDESTRUCTIBLE));
    game.move_object(historian, Zone::Exile);
    game.move_object(historian, Zone::Battlefield);
    assert!(!game.keywords(historian).contains(Keywords::INDESTRUCTIBLE));
}
