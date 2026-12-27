//! Played historic, Equipment, planeswalker and Saga effects from Dominaria.
use super::dom_cards_white_basics::{
    P, advance_to_choice, pass_pair, pay_activation, start_activation, target_card,
};
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

fn finish_targets(game: &mut Game) {
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
}

fn untap(game: &mut Game, card: CardId) {
    game.state.objects[card as usize].tapped = false;
}

fn library_pick(game: &mut Game, card: CardId) {
    act(game, Action::SelectLibrary { card });
    if game
        .legal_actions()
        .contains(&Action::FinishLibrarySelection)
    {
        act(game, Action::FinishLibrarySelection);
    }
}

#[test]
fn historic_casts_tap_the_opposing_target_grow_the_disciple_and_untap_traxos() {
    let mut game = scenario(P);
    let trapper = put(&mut game, P, "D'Avenant Trapper", Zone::Battlefield);
    let disciple = put(&mut game, P, "Serra Disciple", Zone::Battlefield);
    let traxos = put(&mut game, P, "Traxos, Scourge of Kroog", Zone::Hand);
    let opposing = put(&mut game, P.other(), "Grizzly Bears", Zone::Battlefield);
    let shock = put(&mut game, P, "Shock", Zone::Hand);
    let artifact = put(&mut game, P, "Mox Amber", Zone::Hand);
    game.move_object(trapper, Zone::Hand);
    game.move_object(disciple, Zone::Hand);
    cast(&mut game, traxos, None);
    settle(&mut game);
    assert!(game.object_view(traxos).tapped);
    game.begin_step(Step::Untap);
    assert!(game.object_view(traxos).tapped);
    game.begin_step(Step::Main1);
    game.give_priority();
    for permanent in [trapper, disciple] {
        cast(&mut game, permanent, None);
        settle(&mut game);
    }
    cast(&mut game, shock, Some(Target::Player(P.other())));
    settle(&mut game);
    assert!(game.object_view(traxos).tapped);
    assert!(!game.object_view(opposing).tapped);
    assert_eq!(stats(&game, disciple), (1, 1));
    cast(&mut game, artifact, None);
    advance_to_choice(&mut game, |pending| {
        matches!(pending, Pending::Targets { .. })
    });
    target_card(&mut game, opposing);
    finish_targets(&mut game);
    while matches!(game.state.pending, Pending::OrderTriggers { .. }) {
        choose(&mut game, |action| {
            matches!(action, Action::PutTrigger { .. })
        });
    }
    settle(&mut game);
    assert!(game.object_view(opposing).tapped);
    assert!(!game.object_view(traxos).tapped);
    assert_eq!(stats(&game, disciple), (2, 2));
    assert!(
        game.keywords(disciple)
            .contains(Keywords::FLYING.union(Keywords::FIRST_STRIKE))
    );
}

#[test]
fn discount_providers_match_aura_equipment_and_other_historic_spells_once_each() {
    let mut game = scenario(P);
    let danitha = put(&mut game, P, "Danitha Capashen, Paragon", Zone::Battlefield);
    let familiar = put(&mut game, P, "Jhoira's Familiar", Zone::Battlefield);
    assert!(
        game.keywords(danitha).contains(
            Keywords::FIRST_STRIKE
                .union(Keywords::VIGILANCE)
                .union(Keywords::LIFELINK)
        )
    );
    assert!(game.keywords(familiar).contains(Keywords::FLYING));
    for (name, payable, target) in [
        (
            "On Serra's Wings",
            [1, 0, 0, 0, 0, 1],
            Some(Target::Card(danitha)),
        ),
        ("Jousting Lance", [0; 6], None),
        ("Icy Manipulator", [0, 0, 0, 0, 0, 3], None),
        ("Aven Sentry", [1, 0, 0, 0, 0, 3], None),
    ] {
        let id = put(&mut game, P, name, Zone::Hand);
        game.state.players[P.index()].mana = payable;
        cast(&mut game, id, target);
        settle(&mut game);
        assert_eq!(game.state.players[P.index()].mana, [0; 6], "{name}");
    }
}

#[test]
fn board_the_weatherlight_reveals_one_card_from_an_exact_private_five() {
    let mut game = scenario(P);
    let board = put(&mut game, P, "Board the Weatherlight", Zone::Hand);
    let nonhistoric = put(&mut game, P, "Charge", Zone::Library);
    let land = put(&mut game, P, "Boseiju, Who Endures", Zone::Library);
    let saga = put(&mut game, P, "History of Benalia", Zone::Library);
    let artifact = put(&mut game, P, "Mox Amber", Zone::Library);
    let blank = put(&mut game, P, "Grizzly Bears", Zone::Library);
    cast(&mut game, board, None);
    pass_pair(&mut game);
    let view = game.observe(P).library_selection.unwrap();
    assert_eq!(view.remaining.len(), 5);
    for qualifying in [land, saga, artifact] {
        assert!(view.candidates.contains(&game.object_ref(qualifying)));
    }
    assert!(game.observe(P.other()).library_selection.is_none());
    for ineligible in [nonhistoric, blank] {
        reject(&mut game, Action::SelectLibrary { card: ineligible });
    }
    library_pick(&mut game, land);
    assert_eq!(game.object_view(land).zone, Zone::Hand);
    assert!(game.state.known_hand.contains(&game.object_ref(land)));
    for remainder in [nonhistoric, saga, artifact, blank] {
        assert_eq!(game.object_view(remainder).zone, Zone::Library);
    }
}

#[test]
fn karn_pays_each_loyalty_cost_and_the_opponent_selects_the_public_card() {
    let mut game = scenario(P);
    let karn = put(&mut game, P, "Karn, Scion of Urza", Zone::Hand);
    put(&mut game, P, "Mox Amber", Zone::Battlefield);
    let first = put(&mut game, P, "Grizzly Bears", Zone::Library);
    let second = put(&mut game, P, "Hill Giant", Zone::Library);
    cast(&mut game, karn, None);
    settle(&mut game);
    assert_eq!(game.counter_count(karn, CounterKind::Loyalty), 5);
    pay_activation(&mut game, karn, 0, None);
    pass_pair(&mut game);
    assert_eq!(game.actor(), Some(P.other()));
    for seat in [P, P.other()] {
        let choice = game.observe(seat).library_selection.unwrap();
        assert!(choice.public && choice.reveal);
        assert_eq!(
            choice
                .remaining
                .iter()
                .map(|row| row.id)
                .collect::<Vec<_>>(),
            vec![second, first]
        );
    }
    library_pick(&mut game, second);
    settle(&mut game);
    assert_eq!(game.counter_count(karn, CounterKind::Loyalty), 6);
    assert_eq!(game.object_view(second).zone, Zone::Hand);
    assert_eq!(game.object_view(first).zone, Zone::Exile);
    assert_eq!(game.counter_count(first, CounterKind::Silver), 1);
    game.state.objects[karn as usize].loyalty_usage = LoyaltyUsage::UNUSED;
    pay_activation(&mut game, karn, 1, None);
    pass_pair(&mut game);
    let object = game.object_ref(first);
    act(&mut game, Action::ChooseEffectObject { object });
    settle(&mut game);
    assert_eq!(game.object_view(first).zone, Zone::Hand);
    assert_eq!(game.counter_count(first, CounterKind::Silver), 0);
    assert_eq!(game.counter_count(karn, CounterKind::Loyalty), 5);
    game.state.objects[karn as usize].loyalty_usage = LoyaltyUsage::UNUSED;
    pay_activation(&mut game, karn, 2, None);
    settle(&mut game);
    let token = game
        .observe(P)
        .objects
        .into_iter()
        .find(|row| row.card == Card::from_catalogue_id(5345))
        .unwrap();
    assert_eq!(stats(&game, token.id), (2, 2));
    assert_eq!(game.counter_count(karn, CounterKind::Loyalty), 3);
}

#[test]
fn blackblade_uses_two_equip_prices_and_lance_follows_the_equipment_controllers_turn() {
    let mut game = scenario(P);
    let blade = put(&mut game, P, "Blackblade Reforged", Zone::Battlefield);
    let lance = put(&mut game, P, "Jousting Lance", Zone::Battlefield);
    let legend = put(&mut game, P, "Baird, Steward of Argive", Zone::Battlefield);
    let normal = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    put(&mut game, P, "Forest", Zone::Battlefield);
    put(&mut game, P, "Plains", Zone::Battlefield);
    put(&mut game, P.other(), "Plains", Zone::Battlefield);
    game.state.players[P.index()].mana = [0, 0, 0, 0, 0, 3];
    pay_activation(&mut game, blade, 0, Some(legend));
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].mana, [0; 6]);
    assert_eq!(stats(&game, legend), (4, 6));
    game.state.players[P.index()].mana[5] = 7;
    pay_activation(&mut game, blade, 1, Some(normal));
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].mana, [0; 6]);
    assert_eq!(stats(&game, legend), (2, 4));
    assert_eq!(stats(&game, normal), (4, 4));
    game.state.players[P.index()].mana[5] = 3;
    pay_activation(&mut game, lance, 0, Some(normal));
    settle(&mut game);
    assert_eq!(stats(&game, normal), (6, 4));
    assert!(game.keywords(normal).contains(Keywords::FIRST_STRIKE));
    game.state.active = P.other();
    assert_eq!(stats(&game, normal), (6, 4));
    assert!(!game.keywords(normal).contains(Keywords::FIRST_STRIKE));
}

#[test]
fn helm_copies_the_actual_attached_legend_with_separate_haste() {
    let mut game = scenario(P);
    let helm = put(&mut game, P, "Helm of the Host", Zone::Battlefield);
    let legend = put(&mut game, P, "Evra, Halcyon Witness", Zone::Battlefield);
    pay_activation(&mut game, helm, 0, Some(legend));
    settle(&mut game);
    game.begin_step(Step::BeginCombat);
    game.prepare_triggers();
    settle(&mut game);
    let token = game
        .observe(P)
        .objects
        .into_iter()
        .find(|row| row.zone == Zone::Battlefield && row.is_token())
        .unwrap();
    assert_eq!(token.card, game.object_view(legend).card);
    assert!(!token.is_legendary());
    assert!(
        token
            .keywords
            .contains(Keywords::HASTE.union(Keywords::LIFELINK))
    );
    assert!(
        !game
            .copiable_recipe(token.reference)
            .overrides
            .unwrap()
            .keywords
            .contains(Keywords::HASTE)
    );
}

#[test]
fn compass_adds_a_chosen_type_while_leaving_the_target_land_and_its_types_intact() {
    let mut game = scenario(P);
    let compass = put(&mut game, P, "Navigator's Compass", Zone::Hand);
    let land = put(&mut game, P, "Temple Garden", Zone::Battlefield);
    let foreign = put(&mut game, P.other(), "Island", Zone::Battlefield);
    let life = game.state.players[P.index()].life;
    cast(&mut game, compass, None);
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].life, life + 3);
    start_activation(&mut game, compass, 0);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(foreign),
        },
    );
    target_card(&mut game, land);
    finish_targets(&mut game);
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    assert!(game.object_view(compass).tapped);
    pass_pair(&mut game);
    act(
        &mut game,
        Action::ChooseBasicLandType {
            land_type: BasicLandType::Swamp,
        },
    );
    for subtype in ["Forest", "Plains", "Swamp"] {
        assert!(game.has_subtype(land, subtype));
    }
    assert!(!game.has_subtype(foreign, "Swamp"));
}

#[test]
fn mox_amber_and_two_powerstone_shards_produce_exact_live_mana() {
    let mut game = scenario(P);
    let mox = put(&mut game, P, "Mox Amber", Zone::Battlefield);
    let first = put(&mut game, P, "Powerstone Shard", Zone::Battlefield);
    put(&mut game, P, "Powerstone Shard", Zone::Battlefield);
    put(&mut game, P.other(), "Powerstone Shard", Zone::Battlefield);
    put(&mut game, P, "Boseiju, Who Endures", Zone::Battlefield);
    game.state.players[P.index()].mana = [0; 6];
    choose(
        &mut game,
        |action| matches!(action, Action::ActivateMana { card, production, .. } if *card == mox && *production == [0; 6]),
    );
    assert_eq!(game.state.players[P.index()].mana, [0; 6]);
    untap(&mut game, mox);
    put(&mut game, P, "Danitha Capashen, Paragon", Zone::Battlefield);
    choose(
        &mut game,
        |action| matches!(action, Action::ActivateMana { card, production, .. } if *card == mox && *production == [1, 0, 0, 0, 0, 0]),
    );
    choose(
        &mut game,
        |action| matches!(action, Action::ActivateMana { card, production, .. } if *card == first && *production == [0, 0, 0, 0, 0, 2]),
    );
    assert_eq!(game.state.players[P.index()].mana, [1, 0, 0, 0, 0, 2]);
}

#[test]
fn kwende_and_on_serras_wings_grant_their_own_live_ability_layers() {
    let mut game = scenario(P);
    let kwende = put(&mut game, P, "Kwende, Pride of Femeref", Zone::Battlefield);
    let danitha = put(&mut game, P, "Danitha Capashen, Paragon", Zone::Battlefield);
    let bear = put(&mut game, P.other(), "Grizzly Bears", Zone::Battlefield);
    let aura = put(&mut game, P, "On Serra's Wings", Zone::Hand);
    assert!(game.keywords(danitha).contains(Keywords::DOUBLE_STRIKE));
    assert!(game.keywords(kwende).contains(Keywords::DOUBLE_STRIKE));
    cast(&mut game, aura, Some(Target::Card(bear)));
    settle(&mut game);
    assert!(game.object_view(bear).is_legendary());
    assert_eq!(stats(&game, bear), (3, 3));
    assert!(
        game.keywords(bear).contains(
            Keywords::FLYING
                .union(Keywords::VIGILANCE)
                .union(Keywords::LIFELINK)
        )
    );
    game.move_object(kwende, Zone::Graveyard);
    assert!(!game.keywords(danitha).contains(Keywords::DOUBLE_STRIKE));
    game.move_object(aura, Zone::Graveyard);
    assert!(!game.object_view(bear).is_legendary());
    assert_eq!(stats(&game, bear), (2, 2));
}

#[test]
fn shalai_protects_its_controller_walkers_and_other_creatures_and_counters_its_team() {
    let mut game = scenario(P);
    let angel = put(&mut game, P, "Shalai, Voice of Plenty", Zone::Battlefield);
    let creature = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let planeswalker = put(&mut game, P, "Karn, Scion of Urza", Zone::Battlefield);
    game.add_counter(planeswalker, CounterKind::Loyalty, 5);
    let shock = put(&mut game, P.other(), "Shock", Zone::Hand);
    assert!(!game.keywords(angel).contains(Keywords::HEXPROOF));
    assert!(game.keywords(creature).contains(Keywords::HEXPROOF));
    assert!(game.keywords(planeswalker).contains(Keywords::HEXPROOF));
    pay_activation(&mut game, angel, 0, None);
    settle(&mut game);
    for recipient in [angel, creature] {
        assert_eq!(game.counter_count(recipient, CounterKind::PlusOne), 1);
    }
    act(&mut game, Action::Pass);
    act(&mut game, Action::AnnounceCast { card: shock });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(P),
        },
    );
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(planeswalker),
        },
    );
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(creature),
        },
    );
    assert!(game.legal_actions().contains(&Action::ChooseTarget {
        target: Target::Card(angel)
    }));
}
