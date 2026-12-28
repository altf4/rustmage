//! Played loyalty, Pirate combat, and exact exile links.
use super::*;
use rustmage_core::cards::authored::CardRules;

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

fn pay_if_due(game: &mut Game) {
    if game
        .legal_actions()
        .iter()
        .any(|action| matches!(action, Action::PayCosts { .. }))
    {
        pay(game);
    }
}

fn token(game: &Game, player: Player, subtype: &str) -> ObjectView {
    game.observe(player)
        .objects
        .into_iter()
        .find(|row| {
            row.zone == Zone::Battlefield
                && row.controller == player
                && row.is_token()
                && row.has_subtype(subtype)
        })
        .unwrap()
}

const DOUBLE_STRIKER: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    keywords: Keywords::DOUBLE_STRIKE,
    ..CardRules::EMPTY
};

fn advance(game: &mut Game, step: Step) {
    for _ in 0..32 {
        if game.state.step == step {
            return;
        }
        if game.state.pending == Pending::Blockers {
            act(game, Action::FinishBlockers);
        } else {
            choose(game, |action| {
                matches!(action, Action::Pass | Action::AssignDamage { .. })
            });
        }
    }
    panic!("could not reach {step:?}");
}

#[test]
fn brass_boosts_other_pirates_and_steals_after_three_distinct_combat_hits() {
    let admiral = Card::from_name("Admiral Beckett Brass").unwrap();
    let striker = Card::from_name("Goblin Trailblazer").unwrap();
    let _rules = fixture_rules::activate(&[(striker, &DOUBLE_STRIKER)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let source = spawn(&mut game, player, admiral, Zone::Hand);
    let striker = spawn(&mut game, player, striker, Zone::Battlefield);
    let pirate_two = put(&mut game, player, "Fathom Fleet Boarder", Zone::Battlefield);
    let pirate_three = put(&mut game, player, "Kitesail Corsair", Zone::Battlefield);
    let bolt = put(&mut game, player, "Lightning Strike", Zone::Hand);
    let treasure = put(&mut game, opponent, "Prophetic Prism", Zone::Battlefield);
    let enemy_land = put(&mut game, opponent, "Forest", Zone::Battlefield);
    let own_creature = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    for card in [striker, pirate_two, pirate_three] {
        game.state.objects[card as usize].summoning_sick = false;
    }

    game.begin_step(Step::BeginCombat);
    game.give_priority();
    advance(&mut game, Step::Attackers);
    for card in [striker, pirate_two] {
        act(&mut game, Action::Attack { card });
    }
    let board = |mut combat: Game, third: Option<CardId>| {
        if let Some(card) = third {
            act(&mut combat, Action::Attack { card });
        }
        act(&mut combat, Action::FinishAttackers);
        advance(&mut combat, Step::Main2);
        combat.state.players[player.index()].mana = [8; 6];
        cast(&mut combat, bolt, Some(Target::Card(striker)));
        settle(&mut combat);
        assert_eq!(combat.object_view(striker).zone, Zone::Graveyard);
        cast(&mut combat, source, None);
        settle(&mut combat);
        assert_eq!(stats(&combat, source), (3, 3));
        assert_eq!(stats(&combat, pirate_two), (4, 4));
        assert_eq!(stats(&combat, own_creature), (2, 2));
        combat
    };

    let mut two = board(game.clone(), None);
    assert_eq!(two.state.players[opponent.index()].life, 13);
    assert_eq!(
        two.observe(opponent)
            .players_combat_damaged_by_three_pirates,
        None
    );
    advance(&mut two, Step::End);
    assert_eq!(two.state.pending, Pending::Priority);
    assert_eq!(two.object_view(treasure).controller, opponent);

    let mut three = board(game, Some(pirate_three));
    assert_eq!(three.state.players[opponent.index()].life, 11);
    for viewer in [player, opponent] {
        assert_eq!(
            three
                .observe(viewer)
                .players_combat_damaged_by_three_pirates,
            Some([false, true]),
        );
    }
    advance(&mut three, Step::End);
    reject(
        &mut three,
        Action::ChooseTarget {
            target: Target::Card(enemy_land),
        },
    );
    reject(
        &mut three,
        Action::ChooseTarget {
            target: Target::Card(own_creature),
        },
    );
    act(
        &mut three,
        Action::ChooseTarget {
            target: Target::Card(treasure),
        },
    );
    if three.legal_actions().contains(&Action::FinishTargets) {
        act(&mut three, Action::FinishTargets);
    }
    settle(&mut three);
    assert_eq!(three.object_view(treasure).controller, player);
    assert_eq!(three.object_view(treasure).owner, opponent);
}

#[test]
fn dire_fleet_captain_counts_other_pirates_still_attacking() {
    let player = Player::P0;
    let mut game = scenario(player);
    let captain = put(&mut game, player, "Dire Fleet Captain", Zone::Battlefield);
    let pirate = put(&mut game, player, "Fathom Fleet Boarder", Zone::Battlefield);
    let unrelated = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    put(&mut game, player, "Brazen Freebooter", Zone::Battlefield);
    let bolt = put(&mut game, player, "Lightning Strike", Zone::Hand);

    game.begin_step(Step::BeginCombat);
    game.give_priority();
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert_eq!(game.state.pending, Pending::Attackers);
    for card in [captain, pirate, unrelated] {
        game.state.objects[card as usize].summoning_sick = false;
        act(&mut game, Action::Attack { card });
    }
    act(&mut game, Action::FinishAttackers);

    let mut unopposed = game.clone();
    settle(&mut unopposed);
    assert_eq!(unopposed.object_view(captain).power, 3);
    assert_eq!(unopposed.object_view(captain).toughness, 3);

    game.state.players[player.index()].mana = [8; 6];
    cast(&mut game, bolt, Some(Target::Card(pirate)));
    settle(&mut game);
    assert_eq!(game.object_view(pirate).zone, Zone::Graveyard);
    assert_eq!(game.object_view(captain).power, 2);
    assert_eq!(game.object_view(captain).toughness, 2);
}

#[test]
fn hostage_taker_links_return_and_casting_to_the_exact_exiled_card() {
    let definition = Card::from_name("Hostage Taker").unwrap();
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let hostage_taker = spawn(&mut game, player, definition, Zone::Hand);
    let artifact_land = put(&mut game, opponent, "Treasure Vault", Zone::Battlefield);
    let pirate = put(&mut game, opponent, "Brazen Freebooter", Zone::Battlefield);
    let unrelated = put(&mut game, opponent, "Brazen Freebooter", Zone::Exile);
    let disperse = put(&mut game, player, "Disperse", Zone::Hand);
    cast(&mut game, hostage_taker, None);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert!(!game.legal_actions().contains(&Action::ChooseTarget {
        target: Target::Card(hostage_taker),
    }));

    let mut exiled_land = game.clone();
    target(&mut exiled_land, Target::Card(artifact_land));
    settle(&mut exiled_land);
    assert_eq!(exiled_land.object_view(artifact_land).zone, Zone::Exile);
    reject(
        &mut exiled_land,
        Action::PlayLand {
            card: artifact_land,
        },
    );

    target(&mut game, Target::Card(pirate));
    let mut early_departure = game.clone();
    cast(
        &mut early_departure,
        disperse,
        Some(Target::Card(hostage_taker)),
    );
    settle(&mut early_departure);
    assert_eq!(early_departure.object_view(pirate).zone, Zone::Battlefield);
    assert!(early_departure.observe(player).exile_permissions.is_empty());

    settle(&mut game);
    assert_eq!(game.object_view(pirate).zone, Zone::Exile);
    let exact = game.object_ref(pirate);
    assert!(
        game.observe(player)
            .exile_permissions
            .iter()
            .any(|permission| {
                permission.player == player
                    && permission.object == exact
                    && permission.expiry == ExilePlayExpiry::WhileExiled
                    && permission.cast_only
                    && permission.spend_any_mana
            })
    );

    let mut returned = game.clone();
    cast(&mut returned, disperse, Some(Target::Card(hostage_taker)));
    settle(&mut returned);
    assert_eq!(returned.object_view(pirate).zone, Zone::Battlefield);
    assert_eq!(returned.object_view(pirate).controller, opponent);
    assert_ne!(returned.object_ref(pirate), exact);
    assert!(returned.observe(player).exile_permissions.is_empty());

    game.state.players[player.index()].mana = [0, 0, 0, 0, 4, 0];
    reject(&mut game, Action::AnnounceExile { card: unrelated });
    act(&mut game, Action::AnnounceExile { card: pirate });
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(pirate).zone, Zone::Battlefield);
    assert_eq!(game.object_view(pirate).controller, player);
    assert_eq!(game.object_view(pirate).owner, opponent);
    assert_ne!(game.object_ref(pirate), exact);
}

#[test]
fn warrior_poet_has_three_separate_loyalty_abilities_and_exact_damage_receipts() {
    let definition = Card::from_name("Huatli, Warrior Poet").unwrap();
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let walker = spawn(&mut game, player, definition, Zone::Hand);
    let dovin = put(&mut game, player, "Dovin, Hand of Control", Zone::Hand);
    let attack = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let first = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
    let protected = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
    let untouched = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
    cast(&mut game, walker, None);
    settle(&mut game);
    cast(&mut game, dovin, None);
    settle(&mut game);
    announce_ability(&mut game, dovin, 0);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(protected),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    pay_if_due(&mut game);
    settle(&mut game);

    let mut heal = game.clone();
    announce_ability(&mut heal, walker, 0);
    pay_if_due(&mut heal);
    settle(&mut heal);
    assert_eq!(heal.counter_count(walker, CounterKind::Loyalty), 5);
    assert_eq!(heal.state.players[player.index()].life, 22);
    let mut create = game.clone();
    announce_ability(&mut create, walker, 1);
    pay_if_due(&mut create);
    settle(&mut create);
    let dinosaur = token(&create, player, "Dinosaur");
    assert_eq!((dinosaur.power, dinosaur.toughness), (3, 3));
    assert!(dinosaur.keywords.contains(Keywords::TRAMPLE));

    announce_ability(&mut game, walker, 2);
    let mut zero = game.clone();
    act(&mut zero, Action::ChooseSourceCounterAmount { amount: 0 });
    if zero.legal_actions().contains(&Action::FinishTargets) {
        act(&mut zero, Action::FinishTargets);
    }
    pay_if_due(&mut zero);
    settle(&mut zero);
    assert_eq!(zero.counter_count(walker, CounterKind::Loyalty), 3);
    assert_eq!(zero.object_view(first).damage, 0);

    act(&mut game, Action::ChooseSourceCounterAmount { amount: 3 });
    for card in [first, protected] {
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(card),
            },
        );
    }
    act(&mut game, Action::FinishTargets);
    reject(&mut game, Action::AllocateTargetAmount { amount: 0 });
    act(&mut game, Action::AllocateTargetAmount { amount: 2 });
    act(&mut game, Action::AllocateTargetAmount { amount: 1 });
    pay_if_due(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(walker).zone, Zone::Graveyard);
    assert_eq!(game.object_view(first).damage, 2);
    assert_eq!(game.object_view(protected).damage, 0);

    game.state.objects[attack as usize].summoning_sick = false;
    game.begin_step(Step::BeginCombat);
    game.give_priority();
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Attack { card: attack });
    act(&mut game, Action::FinishAttackers);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert_eq!(game.state.pending, Pending::Blockers);
    reject(
        &mut game,
        Action::Block {
            blocker: first,
            attacker: attack,
        },
    );
    assert!(game.legal_actions().contains(&Action::Block {
        blocker: protected,
        attacker: attack
    }));
    assert!(game.legal_actions().contains(&Action::Block {
        blocker: untouched,
        attacker: attack
    }));
}

#[test]
fn tishana_draws_for_still_controlled_creatures_and_reads_live_hand_size() {
    let player = Player::P0;
    let mut start = scenario(player);
    put(&mut start, player, "Bear Cub", Zone::Battlefield);
    put(&mut start, player.other(), "Bear Cub", Zone::Battlefield);
    let tishana = put(&mut start, player, "Tishana, Voice of Thunder", Zone::Hand);

    let mut empty = start.clone();
    cast(&mut empty, tishana, None);
    settle(&mut empty);
    assert_eq!(empty.object_view(tishana).zone, Zone::Graveyard);
    assert_eq!(empty.state.players[player.index()].cards_drawn_this_turn, 1);

    put(&mut start, player, "Grizzly Bears", Zone::Battlefield);
    let spare = put(&mut start, player, "Island", Zone::Hand);
    put(&mut start, player, "Forest", Zone::Hand);
    cast(&mut start, tishana, None);
    assert_eq!(stats(&start, tishana), (2, 2));
    settle(&mut start);
    assert_eq!(stats(&start, tishana), (5, 5));
    assert!(start.observe(player).players[player.index()].no_maximum_hand_size);
    assert!(!start.observe(player).players[player.other().index()].no_maximum_hand_size);
    act(&mut start, Action::PlayLand { card: spare });
    assert_eq!(stats(&start, tishana), (4, 4));
}

#[test]
fn vraska_creates_her_pirate_and_treasure_and_sets_the_actual_targets_life() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let walker = cast_named(&mut game, player, "Vraska, Relic Seeker", None);
    settle(&mut game);
    let artifact = put(&mut game, opponent, "Darksteel Citadel", Zone::Battlefield);
    assert_eq!(game.counter_count(walker, CounterKind::Loyalty), 6);

    let mut pirate = game.clone();
    announce_ability(&mut pirate, walker, 0);
    pay_if_due(&mut pirate);
    settle(&mut pirate);
    let pirate_token = token(&pirate, player, "Pirate");
    assert_eq!((pirate_token.power, pirate_token.toughness), (2, 2));
    assert_eq!(pirate_token.colors, 1 << ChoiceColor::Black.index());
    assert!(pirate_token.keywords.contains(Keywords::MENACE));

    let mut treasure = game.clone();
    announce_ability(&mut treasure, walker, 1);
    target(&mut treasure, Target::Card(artifact));
    pay_if_due(&mut treasure);
    settle(&mut treasure);
    assert_eq!(treasure.object_view(artifact).zone, Zone::Battlefield);
    assert_eq!(token(&treasure, player, "Treasure").controller, player);

    game.add_counter(walker, CounterKind::Loyalty, 4);
    announce_ability(&mut game, walker, 2);
    target(&mut game, Target::Player(opponent));
    pay_if_due(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(walker).zone, Zone::Graveyard);
    assert_eq!(game.state.players[opponent.index()].life, 1);
    assert_eq!(game.state.players[opponent.index()].life_lost_this_turn, 19);
    assert_eq!(game.state.players[player.index()].life, 20);
}
