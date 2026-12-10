//! Compiled Dominaria United cards and their rules decisions.
mod support;

use rustmage as _;
use rustmage_core::{cards::*, engine::*};
use support::*;

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn declare_attackers(game: &mut Game, cards: &[CardId]) {
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    for &card in cards {
        act(game, Action::Attack { card });
    }
    act(game, Action::FinishAttackers);
}

#[test]
fn firenado_damages_a_creature_then_scries_privately() {
    let player = Player::P0;
    let mut game = scenario(player);
    let spell = put(&mut game, player, "Jaya's Firenado", Zone::Hand);
    let rival = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    let top = put(&mut game, player, "Opt", Zone::Library);
    act(&mut game, Action::AnnounceCast { card: spell });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(player.other()),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(rival),
        },
    );
    pay(&mut game);
    pass_pair(&mut game);
    assert!(game.observe(player).library_choice.is_some());
    assert!(game.observe(player.other()).library_choice.is_none());
    act(
        &mut game,
        Action::ArrangeLibrary {
            card: top,
            destination: LibraryDestination::Bottom,
        },
    );
    assert_eq!(game.object_view(rival).zone, Zone::Graveyard);
    assert_eq!(game.state.players[player.index()].library[0], top);
}

#[test]
fn damage_and_growth_sample_current_distinct_basic_land_types() {
    let player = Player::P1;
    let mut game = scenario(player);
    for name in ["Forest", "Mountain", "Island", "Forest"] {
        put(&mut game, player, name, Zone::Battlefield);
    }
    put(&mut game, player.other(), "Plains", Zone::Battlefield);
    let outrider = put(&mut game, player, "Meria's Outrider", Zone::Hand);
    cast(&mut game, outrider, None);
    settle(&mut game);
    assert_eq!(stats(&game, outrider), (4, 4));
    assert!(game.keywords(outrider).contains(Keywords::REACH));
    assert_eq!(game.state.players[player.other().index()].life, 17);

    let rootwalla = put(&mut game, player, "Sunbathing Rootwalla", Zone::Battlefield);
    let boost = game.legal_actions().into_iter().find(
        |action| matches!(action, Action::Activate { card, ability: 0, .. } if *card == rootwalla),
    ).unwrap();
    act(&mut game, boost.clone());
    put(&mut game, player, "Swamp", Zone::Battlefield);
    settle(&mut game);
    assert_eq!(stats(&game, rootwalla), (6, 6));
    reject(&mut game, boost);
}

#[test]
fn sojourner_and_monstrosity_reduce_generic_costs() {
    let player = Player::P0;
    let mut domain = scenario(player);
    for name in ["Island", "Mountain", "Forest", "Island"] {
        put(&mut domain, player, name, Zone::Battlefield);
    }
    let sojourner = put(&mut domain, player, "Yavimaya Sojourner", Zone::Hand);
    domain.state.players[player.index()].mana = [0, 0, 0, 0, 0, 5];
    reject(
        &mut domain,
        Action::Cast {
            card: sojourner,
            target: None,
            payment: [0, 0, 0, 0, 0, 5],
        },
    );
    domain.state.players[player.index()].mana = [0, 0, 0, 0, 1, 4];
    cast(&mut domain, sojourner, None);
    settle(&mut domain);
    assert_eq!(stats(&domain, sojourner), (4, 6));

    let mut power = scenario(player);
    let wurm = put(&mut power, player, "Elfhame Wurm", Zone::Battlefield);
    assert_eq!(stats(&power, wurm), (5, 4));
    assert!(
        power
            .keywords(wurm)
            .contains(Keywords::VIGILANCE.union(Keywords::TRAMPLE))
    );
    let colossal = put(&mut power, player, "Molten Monstrosity", Zone::Hand);
    put(&mut power, player.other(), "Hill Giant", Zone::Battlefield);
    power.state.players[player.index()].mana = [0, 0, 0, 1, 0, 2];
    cast(&mut power, colossal, None);
    settle(&mut power);
    assert_eq!(stats(&power, colossal), (5, 5));
    assert!(power.keywords(colossal).contains(Keywords::TRAMPLE));
}

#[test]
fn devastator_enters_with_its_paid_x_and_has_flying_and_haste() {
    let player = Player::P0;
    let mut game = scenario(player);
    let dragon = put(&mut game, player, "Shivan Devastator", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: dragon });
    act(&mut game, Action::ChooseX { value: 3 });
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(dragon).counters.plus_one, 3);
    assert_eq!(stats(&game, dragon), (3, 3));
    assert!(
        game.keywords(dragon)
            .contains(Keywords::FLYING.union(Keywords::HASTE))
    );
}

#[test]
fn gardener_produces_colored_mana_and_ancient_gains_life_on_entry() {
    let player = Player::P0;
    let mut game = scenario(player);
    let gardener = put(&mut game, player, "Deathbloom Gardener", Zone::Battlefield);
    assert_eq!(stats(&game, gardener), (1, 1));
    assert!(game.keywords(gardener).contains(Keywords::DEATHTOUCH));
    let allowed: Vec<_> = game
        .legal_actions()
        .into_iter()
        .filter(|action| matches!(action, Action::ActivateMana { card, .. } if *card == gardener))
        .collect();
    assert_eq!(allowed.len(), 5);
    let black_mana = allowed.into_iter().find(
        |action| matches!(action, Action::ActivateMana { production, .. } if *production == [0, 0, 1, 0, 0, 0]),
    ).unwrap();
    act(&mut game, black_mana);
    assert_eq!(game.state.players[player.index()].mana[2], 9);
    assert!(game.object_view(gardener).tapped);

    let ancient = put(&mut game, player, "Mossbeard Ancient", Zone::Hand);
    cast(&mut game, ancient, None);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, 25);
    assert_eq!(stats(&game, ancient), (7, 7));
    assert!(game.keywords(ancient).contains(Keywords::TRAMPLE));
}

#[test]
fn chick_counts_the_declaration_and_returns_with_its_entry_counter() {
    let player = Player::P1;
    for count in [2, 3] {
        let mut game = scenario(player);
        let chick = put(&mut game, player, "Phoenix Chick", Zone::Graveyard);
        let original = game.object_ref(chick);
        let attackers: Vec<_> = (0..count)
            .map(|_| put(&mut game, player, "Bear Cub", Zone::Battlefield))
            .collect();
        declare_attackers(&mut game, &attackers);
        if count == 2 {
            assert!(game.state.stack.is_empty());
            continue;
        }
        assert_eq!(
            game.state.stack.last().unwrap().source().unwrap().object,
            original
        );
        pass_pair(&mut game);
        let mut declined = game.clone();
        act(&mut declined, Action::DeclineResolutionMana);
        assert_eq!(declined.object_ref(chick), original);
        act(
            &mut game,
            Action::PayResolutionMana {
                payment: [0, 0, 0, 2, 0, 0],
            },
        );
        let returned = game.object_view(chick);
        assert_eq!(returned.zone, Zone::Battlefield);
        assert!(returned.tapped);
        assert_eq!(returned.counters.plus_one, 1);
        assert!(game.state.attackers.iter().any(|row| row.card == chick));
        assert!(
            returned.keywords.contains(
                Keywords::FLYING
                    .union(Keywords::HASTE)
                    .union(Keywords::CANT_BLOCK)
            )
        );
    }
}

#[test]
fn barkweave_uses_enlist_and_snarespinner_checks_flying() {
    let active = Player::P0;
    let mut enlist = scenario(active);
    let crusher = put(&mut enlist, active, "Barkweave Crusher", Zone::Battlefield);
    let contributor = put(&mut enlist, active, "Elfhame Wurm", Zone::Battlefield);
    declare_attackers(&mut enlist, &[crusher]);
    let object = enlist.object_ref(contributor);
    act(
        &mut enlist,
        Action::ChooseEnlist {
            contributor: Some(object),
        },
    );
    settle(&mut enlist);
    assert_eq!(stats(&enlist, crusher), (7, 5));
    assert!(enlist.object_view(contributor).tapped);

    for (name, expected) in [("Phoenix Chick", 3), ("Bear Cub", 1)] {
        let mut block = scenario(active);
        let attacker = put(&mut block, active, name, Zone::Battlefield);
        let spider = put(
            &mut block,
            active.other(),
            "Snarespinner",
            Zone::Battlefield,
        );
        assert!(block.keywords(spider).contains(Keywords::REACH));
        declare_attackers(&mut block, &[attacker]);
        pass_pair(&mut block);
        act(
            &mut block,
            Action::Block {
                attacker,
                blocker: spider,
            },
        );
        act(&mut block, Action::FinishBlockers);
        settle(&mut block);
        assert_eq!(stats(&block, spider), (expected, 3));
    }
}

#[test]
fn strike_team_kicker_creates_soldiers_and_entry_turn_grants_haste() {
    let player = Player::P0;
    for kicked in [false, true] {
        let mut game = scenario(player);
        let team = put(&mut game, player, "Keldon Strike Team", Zone::Hand);
        act(&mut game, Action::AnnounceCast { card: team });
        act(&mut game, Action::ChooseKicker { pay: kicked });
        pay(&mut game);
        settle(&mut game);
        assert_eq!(stats(&game, team), (3, 1));
        assert_eq!(
            game.controlled_token_ids(player).count(),
            if kicked { 2 } else { 0 }
        );
        for token in game.controlled_token_ids(player) {
            assert!(game.object_view(token).has_subtype("Soldier"));
            assert!(game.keywords(token).contains(Keywords::HASTE));
        }
        let newcomer = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        assert!(game.keywords(newcomer).contains(Keywords::HASTE));
        game.move_object(team, Zone::Exile);
        assert!(!game.keywords(newcomer).contains(Keywords::HASTE));
    }
}

#[test]
fn flamesage_uses_enlisted_power_for_its_private_look_and_free_cast() {
    let player = Player::P0;
    let mut game = scenario(player);
    let sage = put(&mut game, player, "Keldon Flamesage", Zone::Battlefield);
    let bear = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let expensive = put(&mut game, player, "Jaya's Firenado", Zone::Library);
    let candidate = put(&mut game, player, "Divination", Zone::Library);
    declare_attackers(&mut game, &[sage]);
    let object = game.object_ref(bear);
    act(
        &mut game,
        Action::ChooseEnlist {
            contributor: Some(object),
        },
    );
    let look_trigger = game
        .state
        .ordering_triggers
        .iter()
        .find(|item| item.kind == (StackKind::TriggeredAbility { ability: 1 }))
        .unwrap()
        .id;
    act(&mut game, Action::PutTrigger { id: look_trigger });
    pass_pair(&mut game);
    assert_eq!(stats(&game, sage), (4, 3));
    pass_pair(&mut game);
    assert_eq!(
        game.observe(player)
            .library_selection
            .unwrap()
            .remaining
            .len(),
        4
    );
    assert!(game.observe(player.other()).library_selection.is_none());
    reject(&mut game, Action::SelectLibrary { card: expensive });
    act(&mut game, Action::SelectLibrary { card: candidate });
    act(&mut game, Action::FinishLibrarySelection);
    assert_eq!(game.object_view(candidate).zone, Zone::Exile);
    assert!(game.legal_actions().iter().any(
        |action| matches!(action, Action::CastExiledDuringResolution { object, .. } if object.card == candidate),
    ));
    act(&mut game, Action::FinishResolutionCasts);
}
fn cast_kicker(game: &mut Game, card: CardId, kicked: bool, target: Option<Target>) {
    act(game, Action::AnnounceCast { card });
    act(game, Action::ChooseKicker { pay: kicked });
    if let Some(target) = target {
        act(game, Action::ChooseTarget { target });
    }
    pay(game);
    settle(game);
}

#[test]
fn kicked_pump_uses_the_printed_amount_and_only_the_printed_recipients() {
    let player = Player::P0;
    for kicked in [false, true] {
        let mut game = scenario(player);
        let ally = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        let other = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        let enemy = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
        let growth = put(&mut game, player, "Colossal Growth", Zone::Hand);
        cast_kicker(&mut game, growth, kicked, Some(Target::Card(enemy)));
        let expected = if kicked { 6 } else { 5 };
        assert_eq!(stats(&game, enemy), (expected, expected));
        assert_eq!(
            game.keywords(enemy)
                .contains(Keywords::TRAMPLE.union(Keywords::HASTE)),
            kicked
        );
        let strength = put(&mut game, player, "Strength of the Coalition", Zone::Hand);
        cast_kicker(&mut game, strength, kicked, Some(Target::Card(ally)));
        let expected = if kicked { 5 } else { 4 };
        assert_eq!(stats(&game, ally), (expected, expected));
        assert_eq!(game.object_view(other).counters.plus_one, u64::from(kicked));
        assert_eq!(game.object_view(enemy).counters.plus_one, 0);
    }
}

#[test]
fn creatures_apply_only_their_actual_kicker_effects() {
    let player = Player::P1;
    for kicked in [false, true] {
        let mut game = scenario(player);
        let ally = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        let enemy = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
        let badger = put(&mut game, player, "Bog Badger", Zone::Hand);
        cast_kicker(&mut game, badger, kicked, None);
        assert_eq!(stats(&game, badger), (3, 3));
        assert_eq!(game.keywords(ally).contains(Keywords::MENACE), kicked);
        assert_eq!(game.keywords(badger).contains(Keywords::MENACE), kicked);
        assert!(!game.keywords(enemy).contains(Keywords::MENACE));
        let iconoclast = put(&mut game, player, "Yavimaya Iconoclast", Zone::Hand);
        cast_kicker(&mut game, iconoclast, kicked, None);
        let expected = if kicked { (4, 3) } else { (3, 2) };
        assert_eq!(stats(&game, iconoclast), expected);
        assert!(game.keywords(iconoclast).contains(Keywords::TRAMPLE));
        assert_eq!(game.keywords(iconoclast).contains(Keywords::HASTE), kicked);
        assert!(!game.keywords(iconoclast).contains(Keywords::MENACE));
        let branchrider = put(&mut game, player, "Viashino Branchrider", Zone::Hand);
        cast_kicker(&mut game, branchrider, kicked, None);
        let counters = if kicked { 2 } else { 0 };
        assert_eq!(game.object_view(branchrider).counters.plus_one, counters);
        assert!(game.keywords(branchrider).contains(Keywords::HASTE));
        choose(
            &mut game,
            |action| matches!(action, Action::Activate { card, ability: 0, .. } if *card == branchrider),
        );
        settle(&mut game);
        assert_eq!(
            stats(&game, branchrider),
            (3 + i128::from(counters), 1 + i128::from(counters))
        );
    }
}

#[test]
fn tear_asunder_announces_the_target_set_for_its_paid_route() {
    let player = Player::P0;
    for kicked in [false, true] {
        let mut game = scenario(player);
        let spell = put(&mut game, player, "Tear Asunder", Zone::Hand);
        let artifact = put(&mut game, player.other(), "Candy Trail", Zone::Battlefield);
        let creature = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
        let land = put(&mut game, player.other(), "Forest", Zone::Battlefield);
        act(&mut game, Action::AnnounceCast { card: spell });
        act(&mut game, Action::ChooseKicker { pay: kicked });
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(land),
            },
        );
        if !kicked {
            reject(
                &mut game,
                Action::ChooseTarget {
                    target: Target::Card(creature),
                },
            );
        }
        let target = if kicked { creature } else { artifact };
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(target),
            },
        );
        pay(&mut game);
        settle(&mut game);
        assert_eq!(game.object_view(target).zone, Zone::Exile);
    }
}

#[test]
fn gaeas_might_samples_domain_at_resolution_for_an_opposing_target() {
    let player = Player::P1;
    let mut game = scenario(player);
    let target = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    let spell = put(&mut game, player, "Gaea's Might", Zone::Hand);
    put(&mut game, player, "Forest", Zone::Battlefield);
    cast(&mut game, spell, Some(Target::Card(target)));
    put(&mut game, player, "Mountain", Zone::Battlefield);
    settle(&mut game);
    assert_eq!(stats(&game, target), (4, 4));
}

#[test]
fn tail_swipe_increases_only_its_friendly_target_when_cast_in_its_casters_main_phase() {
    let player = Player::P0;
    for own_turn in [false, true] {
        let mut game = scenario(player);
        if !own_turn {
            game.state.active = player.other();
        }
        let swipe = put(&mut game, player, "Tail Swipe", Zone::Hand);
        let ally = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        let foe = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
        announce(&mut game, swipe, &[Target::Card(ally), Target::Card(foe)]);
        settle(&mut game);
        assert_eq!(game.object_view(foe).zone, Zone::Graveyard);
        if own_turn {
            assert_eq!(stats(&game, ally), (3, 3));
            assert_eq!(game.object_view(ally).damage, 2);
        } else {
            assert_eq!(game.object_view(ally).zone, Zone::Graveyard);
        }
    }
}
fn announce_ability(game: &mut Game, card: CardId, ability: u16) {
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
fn domain_creatures_recompute_their_printed_base_size() {
    let player = Player::P1;
    let mut game = scenario(player);
    let forest = put(&mut game, player, "Forest", Zone::Battlefield);
    put(&mut game, player, "Forest", Zone::Battlefield);
    put(&mut game, player, "Mountain", Zone::Battlefield);
    put(&mut game, player.other(), "Plains", Zone::Battlefield);
    let brawler = put(&mut game, player, "Nishoba Brawler", Zone::Battlefield);
    let maro = put(&mut game, player, "Territorial Maro", Zone::Hand);
    assert_eq!(stats(&game, brawler), (2, 3));
    assert!(game.keywords(brawler).contains(Keywords::TRAMPLE));
    assert_eq!(stats(&game, maro), (4, 4));
    cast(&mut game, maro, None);
    settle(&mut game);
    put(&mut game, player, "Island", Zone::Battlefield);
    assert_eq!(stats(&game, brawler), (3, 3));
    assert_eq!(stats(&game, maro), (6, 6));
    game.move_object(forest, Zone::Graveyard);
    assert_eq!(stats(&game, maro), (6, 6));
}

#[test]
fn stalker_ignores_its_own_entry_and_grows_for_another_friendly_creature() {
    let player = Player::P0;
    let mut game = scenario(player);
    let stalker = put(&mut game, player, "Llanowar Stalker", Zone::Hand);
    let bear = put(&mut game, player, "Bear Cub", Zone::Hand);
    cast(&mut game, stalker, None);
    settle(&mut game);
    assert_eq!(stats(&game, stalker), (1, 1));
    cast(&mut game, bear, None);
    settle(&mut game);
    assert_eq!(stats(&game, stalker), (2, 1));
    game.finish_cleanup();
    assert_eq!(stats(&game, stalker), (1, 1));
}

#[test]
fn loamspeaker_keeps_land_types_mana_and_ownership_while_animating() {
    let player = Player::P0;
    let mut game = scenario(player);
    let elf = put(&mut game, player, "Llanowar Loamspeaker", Zone::Battlefield);
    let land = put(&mut game, player, "Forest", Zone::Battlefield);
    let opposing = put(&mut game, player.other(), "Forest", Zone::Battlefield);
    let mana: Vec<_> = game.legal_actions().into_iter().filter(
        |action| matches!(action, Action::ActivateMana { card, ability: 0, .. } if *card == elf),
    ).collect();
    assert_eq!(mana.len(), 5);
    let mut used_mana = game.clone();
    act(&mut used_mana, mana[0].clone());
    assert!(used_mana.object_view(elf).tapped);

    announce_ability(&mut game, elf, 1);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(opposing),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(land),
        },
    );
    if game
        .legal_actions()
        .iter()
        .any(|a| matches!(a, Action::PayCosts { .. }))
    {
        pay(&mut game);
    }
    settle(&mut game);
    let view = game.object_view(land);
    assert_eq!(view.kinds, 1 | 2);
    assert!(view.has_subtype("Elemental") && view.has_subtype("Forest"));
    assert!(view.keywords.contains(Keywords::HASTE));
    assert_eq!(stats(&game, land), (3, 3));
    assert!(
        game.legal_actions()
            .contains(&Action::TapMana { card: land })
    );
    game.finish_cleanup();
    assert_eq!(game.object_view(land).kinds, 2);
}

#[test]
fn baloth_enlists_and_checks_the_blockers_live_power() {
    let player = Player::P0;
    let mut game = scenario(player);
    let baloth = put(&mut game, player, "Linebreaker Baloth", Zone::Battlefield);
    let elf = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let small = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    let big = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
    declare_attackers(&mut game, &[baloth]);
    let object = game.object_ref(elf);
    act(
        &mut game,
        Action::ChooseEnlist {
            contributor: Some(object),
        },
    );
    settle(&mut game);
    assert_eq!(stats(&game, baloth), (6, 5));
    pass_pair(&mut game);
    reject(
        &mut game,
        Action::Block {
            attacker: baloth,
            blocker: small,
        },
    );
    assert!(game.legal_actions().contains(&Action::Block {
        attacker: baloth,
        blocker: big
    }));
    game.add_counter(small, CounterKind::PlusOne, 1);
    assert!(game.legal_actions().contains(&Action::Block {
        attacker: baloth,
        blocker: small
    }));
}

#[test]
fn tortoise_enlists_and_its_ward_counters_an_unpaid_opposing_spell() {
    let player = Player::P0;
    let mut game = scenario(player);
    let turtle = put(&mut game, player, "Hexbane Tortoise", Zone::Battlefield);
    let ally = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let removal = put(&mut game, player.other(), "Lightning Strike", Zone::Hand);
    let mut attack = game.clone();
    declare_attackers(&mut attack, &[turtle]);
    let object = attack.object_ref(ally);
    act(
        &mut attack,
        Action::ChooseEnlist {
            contributor: Some(object),
        },
    );
    settle(&mut attack);
    assert_eq!(stats(&attack, turtle), (5, 2));

    game.state.priority = player.other();
    cast(&mut game, removal, Some(Target::Card(turtle)));
    pass_pair(&mut game);
    act(&mut game, Action::DeclineResolutionMana);
    settle(&mut game);
    assert_eq!(game.object_view(turtle).zone, Zone::Battlefield);
    assert_eq!(game.object_view(turtle).damage, 0);
    assert_eq!(game.object_view(removal).zone, Zone::Graveyard);
}
#[test]
fn vigor_exchanges_life_for_a_green_symbol_and_counters_existing_creatures() {
    let player = Player::P1;
    let mut game = scenario(player);
    let defiler = put(&mut game, player, "Defiler of Vigor", Zone::Battlefield);
    let ally = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let green = put(&mut game, player, "Llanowar Stalker", Zone::Hand);
    let enemy = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    assert!(game.keywords(defiler).contains(Keywords::TRAMPLE));
    game.state.players[player.index()].mana = [0; 6];
    act(&mut game, Action::AnnounceCast { card: green });
    act(&mut game, Action::ChooseDefiler { pay: true });
    while let Some(action) = game.legal_actions().into_iter().find(|a| {
        matches!(
            a,
            Action::BeginOrderedCosts | Action::ChooseCastCost { .. } | Action::PayCosts { .. }
        )
    }) {
        act(&mut game, action);
    }
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, 18);
    assert_eq!(game.object_view(defiler).counters.plus_one, 1);
    assert_eq!(game.object_view(ally).counters.plus_one, 1);
    assert_eq!(game.object_view(green).counters.plus_one, 0);
    assert_eq!(game.object_view(enemy).counters.plus_one, 0);
}

#[test]
fn kicked_hydromancer_copies_the_selected_creature_without_its_counters() {
    let player = Player::P0;
    for kicked in [false, true] {
        let mut game = scenario(player);
        let hydromancer = put(&mut game, player, "Elvish Hydromancer", Zone::Hand);
        let own = put(&mut game, player, "Elfhame Wurm", Zone::Battlefield);
        let foe = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
        game.add_counter(own, CounterKind::PlusOne, 1);
        act(&mut game, Action::AnnounceCast { card: hydromancer });
        act(&mut game, Action::ChooseKicker { pay: kicked });
        pay(&mut game);
        pass_pair(&mut game);
        if kicked {
            reject(
                &mut game,
                Action::ChooseTarget {
                    target: Target::Card(foe),
                },
            );
            act(
                &mut game,
                Action::ChooseTarget {
                    target: Target::Card(own),
                },
            );
        }
        settle(&mut game);
        assert_eq!(stats(&game, hydromancer), (3, 2));
        let token_ids: Vec<_> = game.controlled_token_ids(player).collect();
        assert_eq!(token_ids.len(), usize::from(kicked));
        if let Some(&token) = token_ids.first() {
            assert_eq!(game.object_view(token).name, "Elfhame Wurm");
            assert_eq!(stats(&game, token), (5, 4));
            assert_eq!(game.object_view(token).counters.plus_one, 0);
        }
    }
}

#[test]
fn vinewall_reveals_only_the_land_it_puts_in_hand() {
    let player = Player::P0;
    let mut game = scenario(player);
    let wall = put(&mut game, player, "Floriferous Vinewall", Zone::Hand);
    let chosen = put(&mut game, player, "Island", Zone::Library);
    let nonland = put(&mut game, player, "Opt", Zone::Library);
    cast(&mut game, wall, None);
    pass_pair(&mut game);
    assert!(game.keywords(wall).contains(Keywords::DEFENDER));
    pass_pair(&mut game);
    assert_eq!(
        game.observe(player)
            .library_selection
            .unwrap()
            .remaining
            .len(),
        6
    );
    assert!(game.observe(player.other()).library_selection.is_none());
    reject(&mut game, Action::SelectLibrary { card: nonland });
    act(&mut game, Action::SelectLibrary { card: chosen });
    act(&mut game, Action::FinishLibrarySelection);
    assert_eq!(game.object_view(chosen).zone, Zone::Hand);
    assert!(
        game.observe(player.other())
            .known_hand
            .contains(&game.object_ref(chosen))
    );
    assert!(
        !game
            .observe(player.other())
            .known_hand
            .contains(&game.object_ref(nonland))
    );
}

#[test]
fn visionary_boosts_other_elves_and_offers_a_paid_draw_for_an_elf_spell() {
    let player = Player::P1;
    let mut game = scenario(player);
    let visionary = put(
        &mut game,
        player,
        "Leaf-Crowned Visionary",
        Zone::Battlefield,
    );
    let ally = put(&mut game, player, "Llanowar Loamspeaker", Zone::Battlefield);
    let rival = put(
        &mut game,
        player.other(),
        "Llanowar Loamspeaker",
        Zone::Battlefield,
    );
    let elf = put(&mut game, player, "Llanowar Stalker", Zone::Hand);
    let other = put(&mut game, player, "Bear Cub", Zone::Hand);
    assert_eq!(stats(&game, visionary), (1, 1));
    assert_eq!(stats(&game, ally), (2, 4));
    assert_eq!(stats(&game, rival), (1, 3));
    let mut nonelf = game.clone();
    cast(&mut nonelf, other, None);
    assert_eq!(nonelf.state.stack.len(), 1);
    cast(&mut game, elf, None);
    pass_pair(&mut game);
    let mut decline = game.clone();
    act(&mut decline, Action::DeclineResolutionMana);
    settle(&mut decline);
    assert_eq!(
        decline.state.players[player.index()].cards_drawn_this_turn,
        0
    );
    act(
        &mut game,
        Action::PayResolutionMana {
            payment: [0, 0, 0, 0, 1, 0],
        },
    );
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
}

#[test]
fn scout_searches_a_basic_land_and_only_kicked_casts_create_soldiers() {
    let player = Player::P0;
    for kicked in [false, true] {
        let mut game = scenario(player);
        let scout = put(&mut game, player, "Scout the Wilderness", Zone::Hand);
        let land = put(&mut game, player, "Plains", Zone::Library);
        let wrong = put(&mut game, player, "Opt", Zone::Library);
        act(&mut game, Action::AnnounceCast { card: scout });
        act(&mut game, Action::ChooseKicker { pay: kicked });
        pay(&mut game);
        pass_pair(&mut game);
        reject(&mut game, Action::ChooseSearch { card: wrong });
        act(&mut game, Action::ChooseSearch { card: land });
        if game.legal_actions().contains(&Action::FinishSearch) {
            act(&mut game, Action::FinishSearch);
        }
        settle(&mut game);
        assert_eq!(game.object_view(land).zone, Zone::Battlefield);
        assert!(game.object_view(land).tapped);
        assert_eq!(
            game.controlled_token_ids(player).count(),
            if kicked { 2 } else { 0 }
        );
    }
}

#[test]
fn elder_announces_each_printed_mode_when_its_controller_casts_a_creature() {
    let player = Player::P1;
    for mode in 0..3 {
        let mut game = scenario(player);
        let elder = put(&mut game, player, "Silverback Elder", Zone::Battlefield);
        let creature = put(&mut game, player, "Bear Cub", Zone::Hand);
        let artifact = put(&mut game, player.other(), "Candy Trail", Zone::Battlefield);
        let target_land = put(&mut game, player, "Island", Zone::Library);
        cast(&mut game, creature, None);
        act(&mut game, Action::ChooseMode { mode });
        if mode == 0 {
            act(
                &mut game,
                Action::ChooseTarget {
                    target: Target::Card(artifact),
                },
            );
        }
        pass_pair(&mut game);
        match mode {
            0 => assert_eq!(game.object_view(artifact).zone, Zone::Graveyard),
            1 => {
                assert!(game.observe(player.other()).library_selection.is_none());
                act(&mut game, Action::SelectLibrary { card: target_land });
                act(&mut game, Action::FinishLibrarySelection);
                assert_eq!(game.object_view(target_land).zone, Zone::Battlefield);
                assert!(game.object_view(target_land).tapped);
            }
            2 => assert_eq!(game.state.players[player.index()].life, 24),
            _ => unreachable!(),
        }
        settle(&mut game);
        assert_eq!(stats(&game, elder), (5, 7));
    }
}

#[test]
fn kicked_prodigy_takes_one_card_and_orders_the_other_two() {
    let player = Player::P0;
    let mut game = scenario(player);
    let creature = put(&mut game, player, "Vineshaper Prodigy", Zone::Hand);
    let first = put(&mut game, player, "Forest", Zone::Library);
    let second = put(&mut game, player, "Mountain", Zone::Library);
    let kept = put(&mut game, player, "Opt", Zone::Library);
    act(&mut game, Action::AnnounceCast { card: creature });
    act(&mut game, Action::ChooseKicker { pay: true });
    pay(&mut game);
    pass_pair(&mut game);
    assert_eq!(game.state.stack.len(), 1);
    pass_pair(&mut game);
    assert_eq!(
        game.observe(player)
            .library_selection
            .unwrap()
            .remaining
            .len(),
        3
    );
    act(&mut game, Action::SelectLibrary { card: kept });
    act(&mut game, Action::FinishLibrarySelection);
    act(&mut game, Action::OrderLibraryBottom { card: second });
    act(&mut game, Action::OrderLibraryBottom { card: first });
    assert_eq!(game.object_view(kept).zone, Zone::Hand);
    assert_eq!(
        game.state.players[player.index()].library[..2],
        [first, second]
    );
    assert_eq!(stats(&game, creature), (2, 2));
}
