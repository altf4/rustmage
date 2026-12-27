//! Actual Core Set 2019 green spells, triggered abilities and planeswalkers.
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn begin_ability(game: &mut Game, card: CardId, ability: u16, targets: &[CardId]) {
    act(
        game,
        Action::AnnounceActivate {
            card,
            ability,
            counter_payment: Counters::default(),
        },
    );
    for &card in targets {
        act(
            game,
            Action::ChooseTarget {
                target: Target::Card(card),
            },
        );
    }
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
}

#[test]
fn colossal_majesty_checks_power_at_its_own_upkeep_and_again_at_resolution() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    put(&mut game, player, "Colossal Majesty", Zone::Battlefield);
    let qualifying = put(&mut game, player, "Thornhide Wolves", Zone::Battlefield);
    put(&mut game, player, "Centaur Courser", Zone::Battlefield);
    let removal = put(&mut game, opponent, "Murder", Zone::Hand);
    let expected = game.top_library_card(player).unwrap();

    let mut wrong_turn = game.clone();
    wrong_turn.state.active = opponent;
    wrong_turn.begin_step(Step::Upkeep);
    wrong_turn.give_priority();
    wrong_turn.prepare_triggers();
    assert!(wrong_turn.state.stack.is_empty());
    let mut too_small = game.clone();
    too_small.move_object(qualifying, Zone::Graveyard);
    too_small.begin_step(Step::Upkeep);
    too_small.give_priority();
    too_small.prepare_triggers();
    assert!(too_small.state.stack.is_empty());

    game.begin_step(Step::Upkeep);
    game.give_priority();
    game.prepare_triggers();
    assert_eq!(game.state.stack.len(), 1);
    let mut interrupted = game.clone();
    interrupted.state.priority = opponent;
    cast(&mut interrupted, removal, Some(Target::Card(qualifying)));
    settle(&mut interrupted);
    assert_eq!(interrupted.object_view(expected).zone, Zone::Library);

    settle(&mut game);
    assert_eq!(game.object_view(expected).zone, Zone::Hand);
}

#[test]
fn druid_of_horns_reacts_to_its_controllers_aura_cast_on_the_exact_druid() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let druid = put(&mut game, player, "Druid of Horns", Zone::Battlefield);
    let foreign_aura = put(&mut game, opponent, "Kasmina's Transmutation", Zone::Hand);
    let growth = put(&mut game, player, "Titanic Growth", Zone::Hand);
    let aura = put(&mut game, player, "Oakenform", Zone::Hand);
    let mut rival_cast = game.clone();
    rival_cast.state.active = opponent;
    rival_cast.state.priority = opponent;
    cast(&mut rival_cast, foreign_aura, Some(Target::Card(druid)));
    assert_eq!(rival_cast.state.stack.len(), 1);
    settle(&mut rival_cast);
    assert_eq!(rival_cast.controlled_token_ids(player).count(), 0);

    cast(&mut game, growth, Some(Target::Card(druid)));
    assert_eq!(game.state.stack.len(), 1);
    settle(&mut game);
    cast(&mut game, aura, Some(Target::Card(druid)));
    assert_eq!(game.state.stack.len(), 2);
    pass_pair(&mut game);
    let beasts: Vec<_> = game.controlled_token_ids(player).collect();
    assert_eq!(beasts.len(), 1);
    let beast = game.object_view(beasts[0]);
    assert_eq!(beast.card, Card::from_catalogue_id(5271));
    assert_eq!((beast.power, beast.toughness, beast.colors), (3, 3, 1 << 4));
    assert!(beast.has_subtype("Beast"));
    assert_eq!(game.object_view(aura).zone, Zone::Stack);
    settle(&mut game);
}

#[test]
fn highland_game_and_rhox_oracle_produce_their_separate_zone_trigger_outcomes() {
    let player = Player::P0;
    let mut game = scenario(player);
    let elk = put(&mut game, player, "Highland Game", Zone::Hand);
    let oracle = put(&mut game, player, "Rhox Oracle", Zone::Hand);
    let shock = put(&mut game, player, "Shock", Zone::Hand);
    cast(&mut game, elk, None);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, 20);
    cast(&mut game, shock, Some(Target::Card(elk)));
    settle(&mut game);
    assert_eq!(game.object_view(elk).zone, Zone::Graveyard);
    assert_eq!(game.state.players[player.index()].life, 22);
    let top = game.top_library_card(player).unwrap();
    cast(&mut game, oracle, None);
    settle(&mut game);
    assert_eq!(stats(&game, oracle), (4, 2));
    assert_eq!(game.object_view(top).zone, Zone::Hand);
}

#[test]
fn naturalize_destroys_either_printed_type_and_recollect_recovers_only_own_cards() {
    let player = Player::P0;
    let mut game = scenario(player);
    let creature = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let aura = put(&mut game, player, "Oakenform", Zone::Hand);
    cast(&mut game, aura, Some(Target::Card(creature)));
    settle(&mut game);
    let artifact = put(
        &mut game,
        player.other(),
        "Witching Well",
        Zone::Battlefield,
    );
    let spell = put(&mut game, player, "Naturalize", Zone::Hand);
    let mut invalid = game.clone();
    act(&mut invalid, Action::AnnounceCast { card: spell });
    reject(
        &mut invalid,
        Action::ChooseTarget {
            target: Target::Card(creature),
        },
    );
    for recipient in [artifact, aura] {
        let mut branch = game.clone();
        cast(&mut branch, spell, Some(Target::Card(recipient)));
        settle(&mut branch);
        assert_eq!(branch.object_view(recipient).zone, Zone::Graveyard);
    }

    let recollect = put(&mut game, player, "Recollect", Zone::Hand);
    let own = put(&mut game, player, "Plains", Zone::Graveyard);
    let foreign = put(&mut game, player.other(), "Island", Zone::Graveyard);
    act(&mut game, Action::AnnounceCast { card: recollect });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(foreign),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(own),
        },
    );
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(own).zone, Zone::Hand);
    assert_eq!(game.object_view(foreign).zone, Zone::Graveyard);
}

#[test]
fn prodigious_growth_and_talons_grant_trample_and_talons_can_return() {
    let player = Player::P0;
    let mut game = scenario(player);
    let creature = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let growth = put(&mut game, player, "Prodigious Growth", Zone::Hand);
    let talons = put(&mut game, player, "Talons of Wildwood", Zone::Hand);
    cast(&mut game, growth, Some(Target::Card(creature)));
    settle(&mut game);
    assert_eq!(stats(&game, creature), (9, 9));
    assert!(game.keywords(creature).contains(Keywords::TRAMPLE));
    cast(&mut game, talons, Some(Target::Card(creature)));
    settle(&mut game);
    assert_eq!(stats(&game, creature), (10, 10));

    game.move_object(growth, Zone::Graveyard);
    assert_eq!(stats(&game, creature), (3, 3));
    assert!(game.keywords(creature).contains(Keywords::TRAMPLE));
    game.move_object(talons, Zone::Graveyard);
    assert_eq!(stats(&game, creature), (2, 2));
    assert!(!game.keywords(creature).contains(Keywords::TRAMPLE));
    begin_ability(&mut game, talons, 0, &[]);
    settle(&mut game);
    assert_eq!(game.object_view(talons).zone, Zone::Hand);
}

#[test]
fn runic_armasaur_observes_opposing_creature_and_land_activations_except_mana() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let observer = put(&mut game, player, "Runic Armasaur", Zone::Battlefield);
    let forest = put(&mut game, opponent, "Forest", Zone::Battlefield);
    let wilds = put(&mut game, opponent, "Evolving Wilds", Zone::Battlefield);
    let creature = put(&mut game, opponent, "Devkarin Dissident", Zone::Battlefield);
    let top = game.top_library_card(player).unwrap();
    assert_eq!(stats(&game, observer), (2, 5));
    game.state.priority = opponent;
    act(&mut game, Action::TapMana { card: forest });
    assert!(game.state.stack.is_empty());

    begin_ability(&mut game, wilds, 0, &[]);
    assert_eq!(game.object_view(wilds).zone, Zone::Graveyard);
    assert_eq!(game.state.stack.len(), 2);
    pass_pair(&mut game);
    act(&mut game, Action::ChooseOptional { accept: true });
    assert_eq!(game.object_view(top).zone, Zone::Hand);
    pass_pair(&mut game);
    act(&mut game, Action::FinishSearch);
    settle(&mut game);

    game.state.priority = opponent;
    begin_ability(&mut game, creature, 0, &[]);
    assert_eq!(game.state.stack.len(), 2);
    pass_pair(&mut game);
    act(&mut game, Action::ChooseOptional { accept: false });
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
    assert_eq!(stats(&game, creature), (4, 4));
}

#[test]
fn thorn_lieutenant_creates_an_elf_for_opposing_targets_and_can_pump() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let lieutenant = put(&mut game, player, "Thorn Lieutenant", Zone::Battlefield);
    let own = put(&mut game, player, "Titanic Growth", Zone::Hand);
    let shock = put(&mut game, opponent, "Shock", Zone::Hand);
    let mut own_cast = game.clone();
    cast(&mut own_cast, own, Some(Target::Card(lieutenant)));
    settle(&mut own_cast);
    assert_eq!(own_cast.controlled_token_ids(player).count(), 0);

    game.state.priority = opponent;
    cast(&mut game, shock, Some(Target::Card(lieutenant)));
    assert_eq!(game.state.stack.len(), 2);
    settle(&mut game);
    let tokens: Vec<_> = game.controlled_token_ids(player).collect();
    assert_eq!(tokens.len(), 1);
    let token = game.object_view(tokens[0]);
    assert_eq!(token.card, Card::from_catalogue_id(5310));
    assert_eq!((token.power, token.toughness, token.colors), (1, 1, 1 << 4));
    assert!(token.has_subtype("Elf") && token.has_subtype("Warrior"));

    begin_ability(&mut game, lieutenant, 0, &[]);
    settle(&mut game);
    assert_eq!(stats(&game, lieutenant), (6, 7));
    game.finish_cleanup();
    assert_eq!(stats(&game, lieutenant), (2, 3));
}

#[test]
fn vivien_uses_all_three_loyalty_modes_and_the_jaguar_requires_a_vivien() {
    let player = Player::P0;
    let mut game = scenario(player);
    let vivien = put(&mut game, player, "Vivien of the Arkbow", Zone::Hand);
    let jaguar = put(&mut game, player, "Vivien's Jaguar", Zone::Graveyard);
    let ally = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let enemy = put(
        &mut game,
        player.other(),
        "Grizzly Bears",
        Zone::Battlefield,
    );
    let return_jaguar = Action::AnnounceActivate {
        card: jaguar,
        ability: 0,
        counter_payment: Counters::default(),
    };
    reject(&mut game, return_jaguar);
    cast(&mut game, vivien, None);
    settle(&mut game);
    assert_eq!(game.counter_count(vivien, CounterKind::Loyalty), 5);
    begin_ability(&mut game, jaguar, 0, &[]);
    settle(&mut game);
    assert_eq!(game.object_view(jaguar).zone, Zone::Hand);

    let mut empty = game.clone();
    begin_ability(&mut empty, vivien, 0, &[]);
    settle(&mut empty);
    assert_eq!(empty.counter_count(vivien, CounterKind::Loyalty), 7);
    assert_eq!(empty.counter_count(ally, CounterKind::PlusOne), 0);

    let mut plus = game.clone();
    begin_ability(&mut plus, vivien, 0, &[ally]);
    settle(&mut plus);
    assert_eq!(plus.counter_count(ally, CounterKind::PlusOne), 2);
    assert_eq!(plus.counter_count(vivien, CounterKind::Loyalty), 7);

    let mut minus = game.clone();
    begin_ability(&mut minus, vivien, 1, &[ally, enemy]);
    settle(&mut minus);
    assert_eq!(minus.counter_count(vivien, CounterKind::Loyalty), 2);
    assert_eq!(minus.object_view(enemy).zone, Zone::Graveyard);
    assert_eq!(minus.object_view(ally).damage, 0);

    game.add_counter(vivien, CounterKind::Loyalty, 4);
    begin_ability(&mut game, vivien, 2, &[]);
    settle(&mut game);
    assert_eq!(game.object_view(vivien).zone, Zone::Graveyard);
    assert_eq!(stats(&game, ally), (6, 6));
    assert!(game.keywords(ally).contains(Keywords::TRAMPLE));
    assert_eq!(stats(&game, enemy), (2, 2));
}

#[test]
fn green_and_land_reprints_reuse_their_canonical_identities() {
    for (name, identity) in [
        ("Aggressive Mammoth", 96),
        ("Blanchwood Armor", 438),
        ("Bristling Boar", 9982),
        ("Centaur Courser", 10691),
        ("Colossal Dreadmaw", 9758),
        ("Druid of the Cowl", 1193),
        ("Forest", 4),
        ("Gift of Paradise", 10741),
        ("Gigantosaurus", 1747),
        ("Greenwood Sentinel", 10754),
        ("Island", 1),
        ("Llanowar Elves", 8),
        ("Mountain", 3),
        ("Oakenform", 10812),
        ("Pelakka Wurm", 3123),
        ("Plains", 0),
        ("Plummet", 8345),
        ("Rabid Bite", 3328),
        ("Reclamation Sage", 3424),
        ("Root Snare", 11380),
        ("Swamp", 2),
        ("Titanic Growth", 4614),
        ("Vivien Reid", 4924),
    ] {
        let card = Card::from_catalogue_id(identity);
        assert_eq!(Card::from_name(name), Some(card), "{name}");
        assert!(card.is_supported(), "{name}");
    }
}
