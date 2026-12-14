use super::{activate, pass_pair};
use crate::support::*;
use rustmage::CardName;
use rustmage_core::{cards::*, engine::*};

fn name(name: &str) -> Action {
    Action::ChooseEntryValue {
        value: EntryChoiceValue::CardName(CardName::from_name(name).unwrap()),
    }
}

fn choose_target(game: &mut Game, target: Target) {
    act(game, Action::ChooseTarget { target });
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
}

fn announce_activation(game: &mut Game, card: CardId, ability: u16) {
    act(
        game,
        Action::AnnounceActivate {
            card,
            ability,
            counter_payment: Counters::default(),
        },
    );
}

#[test]
fn nine_lives_prevents_a_source_once_then_its_exact_controller_loses_at_the_threshold() {
    let opponent = Player::P0;
    let player = opponent.other();
    let mut game = scenario(opponent);
    let lives = put(&mut game, player, "Nine Lives", Zone::Battlefield);
    game.add_counter(lives, CounterKind::Incarnation, 8);
    assert!(
        game.object_view(lives)
            .keywords
            .contains(Keywords::HEXPROOF)
    );
    let shock = put(&mut game, opponent, "Shock", Zone::Hand);
    cast(&mut game, shock, Some(Target::Player(player)));
    pass_pair(&mut game);
    assert_eq!(game.state.players[player.index()].life, 20);
    assert_eq!(
        game.object_view(lives)
            .counters
            .get(CounterKind::Incarnation),
        9
    );
    assert_eq!(game.object_view(lives).zone, Zone::Battlefield);
    settle(&mut game);
    assert_eq!(game.object_view(lives).zone, Zone::Exile);
    assert_eq!(game.outcome(), Some(Outcome::Winner(opponent)));
}

#[test]
fn pack_leader_boosts_other_dogs_and_protects_itself_in_actual_combat() {
    let player = Player::P0;
    let mut game = scenario(player);
    let leader = put(&mut game, player, "Pack Leader", Zone::Battlefield);
    let dog = put(&mut game, player, "Selfless Savior", Zone::Battlefield);
    let bear = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let giant = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
    assert_eq!(stats(&game, leader), (2, 2));
    assert_eq!(stats(&game, dog), (2, 2));
    assert_eq!(stats(&game, bear), (2, 2));

    game.begin_step(Step::BeginCombat);
    pass_pair(&mut game);
    act(&mut game, Action::Attack { card: leader });
    act(&mut game, Action::FinishAttackers);
    settle(&mut game);
    pass_pair(&mut game);
    act(
        &mut game,
        Action::Block {
            blocker: giant,
            attacker: leader,
        },
    );
    act(&mut game, Action::FinishBlockers);
    pass_pair(&mut game);
    assert_eq!(game.object_view(leader).zone, Zone::Battlefield);
    assert_eq!(game.object_view(leader).damage, 0);
    assert_eq!(game.object_view(giant).damage, 2);
    game.move_object(leader, Zone::Graveyard);
    assert_eq!(stats(&game, dog), (1, 1));
}

#[test]
fn runed_halo_names_a_card_during_entry_and_blocks_only_matching_targets() {
    let player = Player::P0;
    let mut game = scenario(player);
    let halo = put(&mut game, player, "Runed Halo", Zone::Hand);
    let shock = put(&mut game, player.other(), "Shock", Zone::Hand);
    let helix = put(&mut game, player.other(), "Lightning Helix", Zone::Hand);
    cast(&mut game, halo, None);
    pass_pair(&mut game);
    act(&mut game, name("Shock"));
    settle(&mut game);
    assert_eq!(
        game.object_view(halo).entry_choice,
        Some(EntryChoiceValue::CardName(
            CardName::from_name("Shock").unwrap()
        ))
    );
    act(&mut game, Action::Pass);
    act(&mut game, Action::AnnounceCast { card: shock });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(player),
        },
    );
    choose_target(&mut game, Target::Player(player.other()));
    pay(&mut game);
    settle(&mut game);
    act(&mut game, Action::Pass);
    cast(&mut game, helix, Some(Target::Player(player)));
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, 17);
}

#[test]
fn pursued_whale_creates_an_opposing_pirate_and_taxes_only_a_spell_that_targets_it() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let whale = put(&mut game, player, "Pursued Whale", Zone::Hand);
    let shock = put(&mut game, opponent, "Shock", Zone::Hand);
    cast(&mut game, whale, None);
    settle(&mut game);
    let pirates: Vec<_> = game.controlled_token_ids(opponent).collect();
    assert_eq!(pirates.len(), 1);
    let pirate = game.object_view(pirates[0]);
    assert_eq!(
        (
            pirate.owner,
            pirate.controller,
            pirate.colors,
            pirate.power,
            pirate.toughness
        ),
        (opponent, opponent, 8, 1, 1)
    );
    assert!(pirate.has_subtype("Pirate"));
    assert!(pirate.keywords.contains(Keywords::CANT_BLOCK));
    act(&mut game, Action::Pass);
    game.state.players[opponent.index()].mana = [0, 0, 0, 1, 0, 0];
    let checkpoint = game.snapshot();
    act(&mut game, Action::AnnounceCast { card: shock });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(whale),
        },
    );
    assert!(game.legal_actions().contains(&Action::ChooseTarget {
        target: Target::Player(player)
    }));
    game.restore(&checkpoint).unwrap();
    game.state.players[opponent.index()].mana = [0, 0, 0, 1, 0, 3];
    cast(&mut game, shock, Some(Target::Card(whale)));
    assert_eq!(game.state.players[opponent.index()].mana, [0; 6]);
    settle(&mut game);
    assert_eq!(game.object_view(whale).damage, 2);
}

#[test]
fn necromentia_exiles_selected_exact_cards_and_compensates_only_hand_exiles() {
    let player = Player::P0;
    let victim = player.other();
    let mut game = scenario(player);
    let hand = put(&mut game, victim, "Evolving Wilds", Zone::Hand);
    let kept = put(&mut game, victim, "Evolving Wilds", Zone::Hand);
    let library = put(&mut game, victim, "Evolving Wilds", Zone::Library);
    let grave = put(&mut game, victim, "Evolving Wilds", Zone::Graveyard);
    let spell = put(&mut game, player, "Necromentia", Zone::Hand);
    cast(&mut game, spell, Some(Target::Player(victim)));
    pass_pair(&mut game);
    reject(&mut game, name("Forest"));
    act(&mut game, name("Evolving Wilds"));
    assert!(game.observe(victim).effect_choice.is_none());
    for card in [hand, library, grave] {
        let object = game.object_ref(card);
        act(&mut game, Action::SelectResolutionExile { object });
    }
    act(&mut game, Action::FinishSearch);
    settle(&mut game);
    for card in [hand, library, grave] {
        assert_eq!(game.object_view(card).zone, Zone::Exile);
    }
    assert_eq!(game.object_view(kept).zone, Zone::Hand);
    let mut tokens = game.controlled_token_ids(victim);
    let token = game.object_view(tokens.next().unwrap());
    assert!(tokens.next().is_none());
    assert_eq!((token.power, token.toughness, token.colors), (2, 2, 4));
    assert!(token.has_subtype("Zombie"));
}

#[test]
fn peer_into_the_abyss_rounds_the_chosen_players_draw_and_loss_up() {
    let player = Player::P0;
    for target in [player, player.other()] {
        let mut game = scenario(player);
        let extra = *game.state.players[target.index()].library.last().unwrap();
        game.move_object(extra, Zone::Exile);
        game.state.players[target.index()].life = 7;
        let spell = put(&mut game, player, "Peer into the Abyss", Zone::Hand);
        cast(&mut game, spell, Some(Target::Player(target)));
        settle(&mut game);
        assert_eq!(game.state.players[target.index()].cards_drawn_this_turn, 4);
        assert_eq!(game.state.players[target.index()].library.len(), 3);
        assert_eq!(game.state.players[target.index()].life, 3);
        assert_eq!(
            game.state.players[target.other().index()].cards_drawn_this_turn,
            0
        );
    }
}

#[test]
fn pestilent_haze_separately_shrinks_creatures_or_removes_loyalty_from_both_sides() {
    let player = Player::P0;
    for mode in [0, 1] {
        let mut game = scenario(player);
        let garruk = put(
            &mut game,
            player,
            "Garruk, Veiled Butcher",
            Zone::Battlefield,
        );
        let elspeth = put(
            &mut game,
            player.other(),
            "Elspeth, Storm Slayer",
            Zone::Battlefield,
        );
        let friendly = put(&mut game, player, "Hill Giant", Zone::Battlefield);
        let opposing = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
        game.add_counter(garruk, CounterKind::Loyalty, 4);
        game.add_counter(elspeth, CounterKind::Loyalty, 1);
        game.add_counter(friendly, CounterKind::Loyalty, 4);
        let spell = put(&mut game, player, "Pestilent Haze", Zone::Hand);
        act(&mut game, Action::AnnounceCast { card: spell });
        act(&mut game, Action::ChooseMode { mode });
        pay(&mut game);
        settle(&mut game);
        for card in [friendly, opposing] {
            assert_eq!(stats(&game, card), if mode == 0 { (1, 1) } else { (3, 3) });
        }
        assert_eq!(game.object_view(friendly).counters.loyalty, 4);
        assert_eq!(
            game.object_view(garruk).counters.loyalty,
            if mode == 0 { 4 } else { 2 }
        );
        assert_eq!(
            game.object_view(elspeth).zone,
            if mode == 0 {
                Zone::Battlefield
            } else {
                Zone::Graveyard
            }
        );
    }
}

#[test]
fn secure_the_scene_gives_a_soldier_to_the_target_controller_not_its_owner() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let stolen = put(&mut game, player, "Goldvein Pick", Zone::Battlefield);
    game.change_controller(game.object_ref(stolen), opponent);
    let spell = put(&mut game, player, "Secure the Scene", Zone::Hand);
    cast(&mut game, spell, Some(Target::Card(stolen)));
    settle(&mut game);
    assert_eq!(game.object_view(stolen).zone, Zone::Exile);
    assert_eq!(game.controlled_token_ids(player).count(), 0);
    let pieces: Vec<_> = game.controlled_token_ids(opponent).collect();
    assert_eq!(pieces.len(), 1);
    let soldier = game.object_view(pieces[0]);
    assert_eq!(
        (soldier.power, soldier.toughness, soldier.colors),
        (1, 1, 1)
    );
    assert!(soldier.has_subtype("Soldier"));
}

#[test]
fn see_the_truth_moves_one_ordered_pick_from_hand_and_all_three_from_exile() {
    let player = Player::P0;
    for exile in [false, true] {
        let mut game = scenario(player);
        let cards =
            ["Swamp", "Mountain", "Plains"].map(|name| put(&mut game, player, name, Zone::Library));
        let spell = put(
            &mut game,
            player,
            "See the Truth",
            if exile { Zone::Exile } else { Zone::Hand },
        );
        if exile {
            game.grant_exile_play_permission(player, game.object_ref(spell), false);
            act(&mut game, Action::AnnounceExile { card: spell });
            pay(&mut game);
            settle(&mut game);
            for card in cards {
                assert_eq!(game.object_view(card).zone, Zone::Hand);
            }
        } else {
            cast(&mut game, spell, None);
            pass_pair(&mut game);
            assert!(
                game.observe(player.other())
                    .objects
                    .iter()
                    .all(|object| !cards.contains(&object.id))
            );
            act(&mut game, Action::SelectLibrary { card: cards[1] });
            act(&mut game, Action::FinishLibrarySelection);
            act(&mut game, Action::OrderLibraryBottom { card: cards[0] });
            act(&mut game, Action::OrderLibraryBottom { card: cards[2] });
            settle(&mut game);
            assert_eq!(game.object_view(cards[1]).zone, Zone::Hand);
            assert_eq!(game.object_view(cards[0]).zone, Zone::Library);
            assert_eq!(game.object_view(cards[2]).zone, Zone::Library);
        }
        assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 0);
    }
}

#[test]
fn a_copy_of_see_the_truth_cast_from_exile_still_picks_only_one_card() {
    let player = Player::P0;
    let copier = player.other();
    let mut game = scenario(player);
    let original = put(&mut game, player, "See the Truth", Zone::Exile);
    let favor = put(&mut game, copier, "Return the Favor", Zone::Hand);
    let top =
        ["Swamp", "Mountain", "Plains"].map(|name| put(&mut game, copier, name, Zone::Library));
    let original_top = *game.state.players[player.index()].library.last().unwrap();
    game.grant_exile_play_permission(player, game.object_ref(original), false);
    act(&mut game, Action::AnnounceExile { card: original });
    pay(&mut game);
    act(&mut game, Action::Pass);
    act(&mut game, Action::AnnounceCast { card: favor });
    act(&mut game, Action::ChooseMode { mode: 0 });
    choose_target(&mut game, Target::Spell(original));
    pay(&mut game);
    pass_pair(&mut game);
    assert!(game.state.stack.last().unwrap().is_copy);
    pass_pair(&mut game);
    assert_eq!(game.actor(), Some(copier));
    act(&mut game, Action::SelectLibrary { card: top[1] });
    act(&mut game, Action::FinishLibrarySelection);
    act(&mut game, Action::OrderLibraryBottom { card: top[0] });
    act(&mut game, Action::OrderLibraryBottom { card: top[2] });
    assert_eq!(game.object_view(top[1]).zone, Zone::Hand);
    assert_eq!(game.object_view(top[0]).zone, Zone::Library);
    assert_eq!(game.object_view(top[2]).zone, Zone::Library);
    settle(&mut game);
    assert_eq!(game.object_view(original_top).zone, Zone::Hand);
    assert_eq!(game.state.players[player.index()].library.len(), 5);
    assert_eq!(game.state.players[copier.index()].cards_drawn_this_turn, 0);
}

#[test]
fn radha_privately_shows_the_top_plays_a_land_and_samples_live_lands_on_resolution() {
    let player = Player::P0;
    let mut game = scenario(player);
    let radha = put(&mut game, player, "Radha, Heart of Keld", Zone::Battlefield);
    let land = put(&mut game, player, "Forest", Zone::Library);
    assert!(
        game.object_view(radha)
            .keywords
            .contains(Keywords::FIRST_STRIKE)
    );
    assert_eq!(
        game.observe(player).known_library_top[player.index()]
            .unwrap()
            .object,
        game.object_ref(land)
    );
    assert!(game.observe(player.other()).known_library_top[player.index()].is_none());
    act(&mut game, Action::PlayLand { card: land });
    assert_eq!(game.object_view(land).zone, Zone::Battlefield);
    let next = *game.state.players[player.index()].library.last().unwrap();
    reject(&mut game, Action::PlayLand { card: next });
    activate(&mut game, radha, 0, None);
    put(&mut game, player, "Island", Zone::Battlefield);
    settle(&mut game);
    assert_eq!(stats(&game, radha), (5, 5));
    game.state.active = player.other();
    assert!(
        !game
            .object_view(radha)
            .keywords
            .contains(Keywords::FIRST_STRIKE)
    );
}

#[test]
fn rin_and_seri_trigger_on_both_types_of_one_spell_and_count_live_dogs_and_cats() {
    let player = Player::P0;
    let mut game = scenario(player);
    let duo = put(
        &mut game,
        player,
        "Rin and Seri, Inseparable",
        Zone::Battlefield,
    );
    let changeling = put(&mut game, player, "Masked Vandal", Zone::Hand);
    put(
        &mut game,
        player.other(),
        "Masked Vandal",
        Zone::Battlefield,
    );
    cast(&mut game, changeling, None);
    choose(&mut game, |action| {
        matches!(action, Action::PutTrigger { .. })
    });
    settle(&mut game);
    let tokens: Vec<_> = game
        .controlled_token_ids(player)
        .map(|id| game.object_view(id))
        .collect();
    assert_eq!(tokens.len(), 2);
    assert!(tokens.iter().any(|token| token.has_subtype("Dog")
        && token.colors == 1
        && token.power == 1
        && token.toughness == 1));
    assert!(tokens.iter().any(|token| token.has_subtype("Cat")
        && token.colors == 16
        && token.power == 1
        && token.toughness == 1));
    activate(&mut game, duo, 0, Some(Target::Player(player.other())));
    settle(&mut game);
    assert!(game.object_view(duo).tapped);
    assert_eq!(game.state.players[player.index()].life, 23);
    assert_eq!(game.state.players[player.other().index()].life, 17);
}

#[test]
fn niambi_can_flash_in_and_return_a_stolen_creature_or_pay_a_legendary_discard() {
    let player = Player::P0;
    let owner = player.other();
    let mut game = scenario(owner);
    let stolen = put(&mut game, owner, "Hill Giant", Zone::Battlefield);
    game.change_controller(game.object_ref(stolen), player);
    let niambi = put(&mut game, player, "Niambi, Esteemed Speaker", Zone::Hand);
    act(&mut game, Action::Pass);
    cast(&mut game, niambi, None);
    pass_pair(&mut game);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(niambi),
        },
    );
    choose_target(&mut game, Target::Card(stolen));
    pass_pair(&mut game);
    act(&mut game, Action::ChooseOptional { accept: true });
    settle(&mut game);
    assert_eq!(game.object_view(stolen).zone, Zone::Hand);
    assert_eq!(game.object_view(stolen).owner, owner);
    assert_eq!(game.state.players[player.index()].life, 24);

    let mut game = scenario(player);
    let niambi = put(
        &mut game,
        player,
        "Niambi, Esteemed Speaker",
        Zone::Battlefield,
    );
    let eligible = put(&mut game, player, "Garruk, Veiled Butcher", Zone::Hand);
    let forbidden = put(&mut game, player, "Plains", Zone::Hand);
    announce_activation(&mut game, niambi, 0);
    let object = game.object_ref(forbidden);
    reject(&mut game, Action::ChooseAdditionalCost { object });
    assert!(game.observe(owner).additional_cost.is_none());
    let object = game.object_ref(eligible);
    act(&mut game, Action::ChooseAdditionalCost { object });
    pay(&mut game);
    assert_eq!(game.object_view(eligible).zone, Zone::Graveyard);
    assert!(game.object_view(niambi).tapped);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 2);
}

#[test]
fn obsessive_stitcher_loots_then_sacrifices_itself_to_return_its_own_discard() {
    let player = Player::P0;
    let mut game = scenario(player);
    let stitcher = put(&mut game, player, "Obsessive Stitcher", Zone::Battlefield);
    let discard = put(&mut game, player, "Grizzly Bears", Zone::Library);
    let wrong = put(&mut game, player.other(), "Grizzly Bears", Zone::Graveyard);
    activate(&mut game, stitcher, 0, None);
    pass_pair(&mut game);
    assert!(game.object_view(stitcher).tapped);
    assert_eq!(game.object_view(discard).zone, Zone::Hand);
    act(&mut game, Action::Discard { card: discard });
    game.state.objects[stitcher as usize].tapped = false;
    announce_activation(&mut game, stitcher, 1);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(wrong),
        },
    );
    choose_target(&mut game, Target::Card(discard));
    pay(&mut game);
    assert_eq!(game.object_view(stitcher).zone, Zone::Graveyard);
    settle(&mut game);
    assert_eq!(game.object_view(discard).zone, Zone::Battlefield);
}

#[test]
fn seasoned_hallowblade_can_pay_while_already_tapped() {
    let player = Player::P0;
    let mut game = scenario(player);
    let blade = put(&mut game, player, "Seasoned Hallowblade", Zone::Battlefield);
    let discard = put(&mut game, player, "Forest", Zone::Hand);
    let keep = put(&mut game, player, "Opt", Zone::Hand);
    let hostile = put(&mut game, player.other(), "Island", Zone::Hand);
    game.state.objects[blade as usize].tapped = true;
    announce_activation(&mut game, blade, 0);
    let object = game.object_ref(hostile);
    reject(&mut game, Action::ChooseAdditionalCost { object });
    let object = game.object_ref(discard);
    act(&mut game, Action::ChooseAdditionalCost { object });
    pay(&mut game);
    assert_eq!(game.object_view(discard).zone, Zone::Graveyard);
    assert_eq!(game.object_view(keep).zone, Zone::Hand);
    assert_eq!(game.object_view(blade).zone, Zone::Battlefield);
    assert!(
        !game
            .object_view(blade)
            .keywords
            .contains(Keywords::INDESTRUCTIBLE)
    );
    settle(&mut game);
    assert!(game.object_view(blade).tapped);
    assert!(
        game.object_view(blade)
            .keywords
            .contains(Keywords::INDESTRUCTIBLE)
    );
}
