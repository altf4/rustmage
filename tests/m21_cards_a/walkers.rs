use super::*;
use crate::support::*;

fn cast_walker(game: &mut Game, player: Player, name: &str, starting_loyalty: u64) -> CardId {
    let walker = candidate(game, player, name, Zone::Hand);
    cast(game, walker, None);
    settle(game);
    assert_eq!(
        game.counter_count(walker, CounterKind::Loyalty),
        starting_loyalty
    );
    walker
}

fn loyalty(game: &mut Game, walker: CardId, ability: u16, target: Option<Target>) {
    act(game, announce_activation(walker, ability));
    if let Some(target) = target {
        act(game, Action::ChooseTarget { target });
    }
    finish_announcement(game);
}

fn declare(game: &mut Game, cards: &[CardId]) {
    advance_to(game, |g| g.state.pending == Pending::Attackers);
    for &card in cards {
        act(game, Action::Attack { card });
    }
    act(game, Action::FinishAttackers);
}

fn resolve_attack_callbacks(game: &mut Game, defender: Player) {
    for _ in 0..36 {
        if game.state.stack.is_empty()
            && game.state.resolving.is_none()
            && game.state.pending == Pending::Priority
        {
            return;
        }
        let defender_choice = Action::ChooseEntryAttackingDefender {
            defender: CombatDefender::Player(defender),
        };
        choose(game, |a| {
            matches!(a, Action::Pass | Action::PutTrigger { .. }) || *a == defender_choice
        });
    }
    panic!("attack callbacks still pending");
}

#[test]
fn basri_ket_protects_one_creature_scales_with_nontoken_attackers_and_leaves_a_combat_emblem() {
    let player = Player::P0;
    let mut game = scenario(player);
    let nontoken = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let token = spawn(&mut game, player, Card(5318), Zone::Battlefield);
    let walker = cast_walker(&mut game, player, "Basri Ket", 3);

    let mut first = game.clone();
    loyalty(&mut first, walker, 0, Some(Target::Card(nontoken)));
    settle(&mut first);
    assert_eq!(first.counter_count(walker, CounterKind::Loyalty), 4);
    assert_eq!(first.counter_count(nontoken, CounterKind::PlusOne), 1);
    assert!(first.keywords(nontoken).contains(Keywords::INDESTRUCTIBLE));
    let mut none = game.clone();
    loyalty(&mut none, walker, 0, None);
    settle(&mut none);
    assert_eq!(none.counter_count(walker, CounterKind::Loyalty), 4);
    assert_eq!(none.counter_count(nontoken, CounterKind::PlusOne), 0);

    let mut attack = game.clone();
    loyalty(&mut attack, walker, 1, None);
    settle(&mut attack);
    assert_eq!(attack.counter_count(walker, CounterKind::Loyalty), 1);
    attack.move_object(walker, Zone::Exile);
    let mut only_token = attack.clone();
    let count = attack.state.objects.len();
    declare(&mut only_token, &[token]);
    resolve_attack_callbacks(&mut only_token, player.other());
    assert_eq!(only_token.state.objects.len(), count);
    declare(&mut attack, &[nontoken, token]);
    resolve_attack_callbacks(&mut attack, player.other());
    assert_eq!(attack.state.objects.len(), count + 1);
    let soldier = attack.object_view(count as CardId);
    assert!(
        soldier.is_token() && soldier.has_subtype("Soldier") && soldier.tapped && soldier.attacking
    );
    assert!(!attack.state.attacked_this_turn.contains(&soldier.reference));

    game.add_counter(walker, CounterKind::Loyalty, 3);
    loyalty(&mut game, walker, 2, None);
    settle(&mut game);
    assert_eq!(game.object_view(walker).zone, Zone::Graveyard);
    assert!(
        game.state
            .objects
            .iter()
            .any(|object| object.card == Card(9842) && object.zone == Zone::Command)
    );
    let count = game.state.objects.len();
    pass_pair(&mut game);
    settle(&mut game);
    assert_eq!(game.state.objects.len(), count + 1);
    for id in [nontoken, token, count as CardId] {
        assert_eq!(game.counter_count(id, CounterKind::PlusOne), 1);
    }
}

#[test]
fn basri_devoted_paladin_grants_vigilance_counts_exact_attackers_and_lifts_the_current_team() {
    let player = Player::P0;
    let mut game = scenario(player);
    let bear = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let token = spawn(&mut game, player, Card(5318), Zone::Battlefield);
    let enemy = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    let walker = cast_walker(&mut game, player, "Basri, Devoted Paladin", 4);
    let mut first = game.clone();
    loyalty(&mut first, walker, 0, Some(Target::Card(enemy)));
    settle(&mut first);
    assert_eq!(first.counter_count(enemy, CounterKind::PlusOne), 1);
    assert!(first.keywords(enemy).contains(Keywords::VIGILANCE));

    let mut attack = game.clone();
    loyalty(&mut attack, walker, 1, None);
    settle(&mut attack);
    attack.move_object(walker, Zone::Exile);
    declare(&mut attack, &[bear, token]);
    let mut replaced = attack.clone();
    replaced.move_object(bear, Zone::Exile);
    replaced.move_object(bear, Zone::Battlefield);
    resolve_attack_callbacks(&mut replaced, player.other());
    assert_eq!(replaced.counter_count(bear, CounterKind::PlusOne), 0);
    assert_eq!(replaced.counter_count(token, CounterKind::PlusOne), 1);
    resolve_attack_callbacks(&mut attack, player.other());
    assert_eq!(attack.counter_count(bear, CounterKind::PlusOne), 1);
    assert_eq!(attack.counter_count(token, CounterKind::PlusOne), 1);

    game.add_counter(walker, CounterKind::Loyalty, 2);
    loyalty(&mut game, walker, 2, None);
    settle(&mut game);
    assert_eq!(stats(&game, bear), (4, 4));
    assert_eq!(stats(&game, token), (3, 3));
    assert_eq!(stats(&game, enemy), (2, 2));
    assert!(game.keywords(bear).contains(Keywords::FLYING));
    assert!(game.keywords(token).contains(Keywords::FLYING));
    let late = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    assert_eq!(stats(&game, late), (2, 2));
    assert!(!game.keywords(late).contains(Keywords::FLYING));
}

#[test]
fn flames_catalyst_damages_the_opponent_offers_paid_red_graveyard_casts_and_refills_into_free_casts()
 {
    let player = Player::P0;
    let mut game = scenario(player);
    let walker = cast_walker(&mut game, player, "Chandra, Flame's Catalyst", 5);
    let burn = put(&mut game, player, "Shock", Zone::Graveyard);
    let off_color = put(&mut game, player, "Unsummon", Zone::Graveyard);
    let foreign = put(&mut game, player.other(), "Shock", Zone::Graveyard);
    let nonspell = put(&mut game, player, "Goblin Piker", Zone::Graveyard);
    let mut direct = game.clone();
    loyalty(&mut direct, walker, 0, None);
    settle(&mut direct);
    assert_eq!(
        direct.state.players[player.other().index()].life,
        STARTING_LIFE - 3
    );
    assert_eq!(direct.state.players[player.index()].life, STARTING_LIFE);

    let mut reuse = game.clone();
    act(&mut reuse, announce_activation(walker, 1));
    for card in [off_color, foreign, nonspell] {
        reject(&mut reuse, target(card));
    }
    act(&mut reuse, target(burn));
    finish_announcement(&mut reuse);
    pass_pair(&mut reuse);
    let mut declined = reuse.clone();
    act(&mut declined, Action::FinishResolutionCasts);
    settle(&mut declined);
    assert_eq!(declined.object_view(burn).zone, Zone::Graveyard);
    let previous = reuse.state.players[player.index()].mana;
    let burn_ref = reuse.object_ref(burn);
    choose(
        &mut reuse,
        |a| matches!(a, Action::CastExiledDuringResolution { object, .. } if *object == burn_ref),
    );
    act(
        &mut reuse,
        Action::ChooseTarget {
            target: Target::Player(player.other()),
        },
    );
    finish_announcement(&mut reuse);
    assert_eq!(reuse.object_view(burn).zone, Zone::Stack);
    if reuse
        .legal_actions()
        .contains(&Action::FinishResolutionCasts)
    {
        act(&mut reuse, Action::FinishResolutionCasts);
    }
    settle(&mut reuse);
    assert_eq!(reuse.state.players[player.index()].mana[3], previous[3] - 1);
    assert_eq!(
        reuse.state.players[player.other().index()].life,
        STARTING_LIFE - 2
    );
    assert_eq!(reuse.object_view(burn).zone, Zone::Exile);

    game.add_counter(walker, CounterKind::Loyalty, 3);
    let discarded = put(&mut game, player, "Forest", Zone::Hand);
    let incoming = put(&mut game, player, "Shock", Zone::Library);
    loyalty(&mut game, walker, 2, None);
    pass_pair(&mut game);
    assert_eq!(game.object_view(incoming).zone, Zone::Library);
    act(&mut game, Action::Discard { card: discarded });
    settle(&mut game);
    assert_eq!(game.object_view(discarded).zone, Zone::Graveyard);
    assert_eq!(game.object_view(incoming).zone, Zone::Hand);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 7);
    game.state.players[player.index()].mana = [0; 6];
    act(
        &mut game,
        Action::AnnounceFree {
            card: incoming,
            face: CastFace::Normal,
            flash_surcharge: false,
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(player.other()),
        },
    );
    finish_announcement(&mut game);
    settle(&mut game);
    assert_eq!(
        game.state.players[player.other().index()].life,
        STARTING_LIFE - 2
    );
}

#[test]
fn heart_of_fire_plays_the_top_three_hits_any_target_and_can_cast_red_spells_found_in_both_zones() {
    let player = Player::P0;
    let mut game = scenario(player);
    let walker = cast_walker(&mut game, player, "Chandra, Heart of Fire", 5);
    let card_in_hand = put(&mut game, player, "Forest", Zone::Hand);
    let top = ["Swamp", "Shock", "Negate"].map(|name| put(&mut game, player, name, Zone::Library));
    let grave_burn = put(&mut game, player, "Shock", Zone::Graveyard);
    let wrong_kind = put(&mut game, player, "Goblin Piker", Zone::Graveyard);
    let opponent_card = put(&mut game, player.other(), "Shock", Zone::Graveyard);
    let victim = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    let mut impulse = game.clone();
    loyalty(&mut impulse, walker, 0, None);
    pass_pair(&mut impulse);
    assert_eq!(impulse.object_view(top[0]).zone, Zone::Library);
    act(&mut impulse, Action::Discard { card: card_in_hand });
    settle(&mut impulse);
    assert_eq!(impulse.object_view(card_in_hand).zone, Zone::Graveyard);
    for id in top {
        assert_eq!(impulse.object_view(id).zone, Zone::Exile);
    }
    act(&mut impulse, Action::PlayLand { card: top[0] });
    assert_eq!(impulse.object_view(top[0]).zone, Zone::Battlefield);
    assert!(
        impulse
            .legal_actions()
            .contains(&Action::AnnounceExile { card: top[1] })
    );

    let mut damage = game.clone();
    loyalty(&mut damage, walker, 1, Some(Target::Card(victim)));
    settle(&mut damage);
    assert_eq!(damage.object_view(victim).zone, Zone::Graveyard);

    game.add_counter(walker, CounterKind::Loyalty, 4);
    game.state.players[player.index()].mana = [0; 6];
    loyalty(&mut game, walker, 2, None);
    pass_pair(&mut game);
    assert!(game.observe(player.other()).search_choice.is_none());
    for card in [top[0], top[2], wrong_kind, opponent_card] {
        reject(&mut game, Action::ChooseSearch { card });
    }
    let mut empty = game.clone();
    act(&mut empty, Action::FinishSearch);
    settle(&mut empty);
    assert_eq!(empty.state.players[player.index()].mana[3], 6);
    assert_eq!(empty.object_view(top[1]).zone, Zone::Library);
    for card in [top[1], grave_burn] {
        act(&mut game, Action::ChooseSearch { card });
    }
    act(&mut game, Action::FinishSearch);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].mana[3], 6);
    for card in [top[1], grave_burn] {
        assert_eq!(game.object_view(card).zone, Zone::Exile);
        act(&mut game, Action::AnnounceExile { card });
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Player(player.other()),
            },
        );
        finish_announcement(&mut game);
        settle(&mut game);
        assert_eq!(game.object_view(card).zone, Zone::Graveyard);
    }
    assert_eq!(
        game.state.players[player.other().index()].life,
        STARTING_LIFE - 4
    );
    assert_eq!(game.state.players[player.index()].mana[3], 4);
}
