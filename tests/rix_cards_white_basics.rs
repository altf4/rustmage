//! Played interactions of the authored Rivals white cards.
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn target(card: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(card),
    }
}

fn target_and_finish(game: &mut Game, card: CardId) {
    act(game, target(card));
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
}

fn attack(game: &mut Game, card: CardId) {
    game.begin_step(Step::BeginCombat);
    game.give_priority();
    pass_pair(game);
    act(game, Action::Attack { card });
    act(game, Action::FinishAttackers);
}

#[test]
fn blazing_hope_checks_life_and_divine_verdict_checks_actual_combat() {
    let player = Player::P0;
    let mut game = scenario(player);
    game.state.players[player.index()].life = 3;
    let small = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    let exact = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
    let hope = put(&mut game, player, "Blazing Hope", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: hope });
    reject(&mut game, target(small));
    target_and_finish(&mut game, exact);
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(exact).zone, Zone::Exile);

    let verdict = put(&mut game, player, "Divine Verdict", Zone::Hand);
    let announce = Action::AnnounceCast { card: verdict };
    reject(&mut game, announce);
    game.state.active = player.other();
    attack(&mut game, small);
    act(&mut game, Action::Pass);
    game.state.players[player.index()].mana = [8; 6];
    cast(&mut game, verdict, Some(Target::Card(small)));
    settle(&mut game);
    assert_eq!(game.object_view(small).zone, Zone::Graveyard);
}

#[test]
fn champion_prevents_combat_and_ceratops_gains_life_even_from_lethal_damage() {
    let player = Player::P0;
    let mut game = scenario(player);
    let champion = put(&mut game, player, "Everdawn Champion", Zone::Battlefield);
    let enemy = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
    attack(&mut game, champion);
    pass_pair(&mut game);
    act(
        &mut game,
        Action::Block {
            blocker: enemy,
            attacker: champion,
        },
    );
    act(&mut game, Action::FinishBlockers);
    pass_pair(&mut game);
    assert_eq!(game.object_view(champion).damage, 0);
    assert_eq!(game.object_view(enemy).damage, 2);
    let shock = put(&mut game, player, "Shock", Zone::Hand);
    game.state.players[player.index()].mana = [8; 6];
    cast(&mut game, shock, Some(Target::Card(champion)));
    settle(&mut game);
    assert_eq!(game.object_view(champion).zone, Zone::Graveyard);

    let ceratops = put(&mut game, player, "Imperial Ceratops", Zone::Battlefield);
    for index in 0..2 {
        let strike = put(&mut game, player, "Lightning Strike", Zone::Hand);
        cast(&mut game, strike, Some(Target::Card(ceratops)));
        settle(&mut game);
        assert_eq!(
            game.observe(player).players[player.index()].life,
            22 + index * 2
        );
    }
    assert_eq!(game.object_view(ceratops).zone, Zone::Graveyard);
}

#[test]
fn the_small_dinosaurs_and_vampires_match_their_printed_bodies_and_death_token() {
    let player = Player::P0;
    let mut game = scenario(player);
    let skymarcher = put(&mut game, player, "Exultant Skymarcher", Zone::Hand);
    let raptor = put(&mut game, player, "Raptor Companion", Zone::Hand);
    let martyr = put(&mut game, player, "Martyr of Dusk", Zone::Hand);
    for id in [skymarcher, raptor, martyr] {
        cast(&mut game, id, None);
        settle(&mut game);
        assert_eq!(game.object_view(id).zone, Zone::Battlefield);
    }
    assert_eq!(
        game.stats(skymarcher),
        Stats {
            power: 2,
            toughness: 3
        }
    );
    assert!(
        game.object_view(skymarcher)
            .keywords
            .contains(Keywords::FLYING)
    );
    assert_eq!(
        game.stats(raptor),
        Stats {
            power: 3,
            toughness: 1
        }
    );
    assert_eq!(game.object_view(raptor).keywords, Keywords::NONE);
    let shock = put(&mut game, player, "Shock", Zone::Hand);
    cast(&mut game, shock, Some(Target::Card(martyr)));
    settle(&mut game);
    let tokens: Vec<_> = game.controlled_token_ids(player).collect();
    assert_eq!(tokens.len(), 1);
    let token = game.object_view(tokens[0]);
    assert_eq!(token.card, Card::from_catalogue_id(5575));
    assert!(token.has_subtype("Vampire"));
    assert!(token.keywords.contains(Keywords::LIFELINK));
    assert_eq!(game.stats(token.id), Stats::from(1));
}

#[test]
fn famished_paladin_skips_its_untap_step_but_untaps_for_controller_life_gain() {
    let player = Player::P0;
    let mut game = scenario(player);
    let paladin = put(&mut game, player, "Famished Paladin", Zone::Battlefield);
    let other = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    for id in [paladin, other] {
        game.state.objects[id as usize].tapped = true;
    }
    game.begin_step(Step::Untap);
    assert!(!game.untap_active_player());
    assert!(game.object_view(paladin).tapped);
    assert!(!game.object_view(other).tapped);
    game.begin_step(Step::Main1);
    game.give_priority();
    let gain = put(&mut game, player, "Revitalize", Zone::Hand);
    cast(&mut game, gain, None);
    settle(&mut game);
    assert!(!game.object_view(paladin).tapped);
}

#[test]
fn legion_conquistador_reveals_only_the_chosen_cards_with_its_own_name() {
    let player = Player::P0;
    let mut game = scenario(player);
    let spell = put(&mut game, player, "Legion Conquistador", Zone::Hand);
    let named: Vec<_> = (0..3)
        .map(|_| put(&mut game, player, "Legion Conquistador", Zone::Library))
        .collect();
    let off_name = put(&mut game, player, "Sun Sentinel", Zone::Library);
    cast(&mut game, spell, None);
    pass_pair(&mut game);
    pass_pair(&mut game);
    let mut decline = game.clone();
    act(&mut decline, Action::ChooseOptional { accept: false });
    assert!(
        named
            .iter()
            .all(|&id| decline.object_view(id).zone == Zone::Library)
    );
    act(&mut game, Action::ChooseOptional { accept: true });
    reject(&mut game, Action::ChooseSearch { card: off_name });
    assert!(game.observe(player.other()).actions.is_empty());
    for &id in &named[..2] {
        act(&mut game, Action::ChooseSearch { card: id });
    }
    act(&mut game, Action::FinishSearch);
    for &id in &named[..2] {
        assert_eq!(game.object_view(id).zone, Zone::Hand);
        assert!(
            game.observe(player.other())
                .known_hand
                .contains(&game.object_ref(id))
        );
    }
    assert_eq!(game.object_view(named[2]).zone, Zone::Library);
}

#[test]
fn heliopterus_and_glorifier_choose_their_own_distinct_tribal_recipients() {
    let player = Player::P0;
    let mut game = scenario(player);
    let bird = put(&mut game, player, "Majestic Heliopterus", Zone::Battlefield);
    let friend = put(&mut game, player, "Raptor Companion", Zone::Battlefield);
    let enemy = put(
        &mut game,
        player.other(),
        "Raptor Companion",
        Zone::Battlefield,
    );
    let vampire = put(
        &mut game,
        player,
        "Vampire of the Dire Moon",
        Zone::Battlefield,
    );
    let glorifier = put(&mut game, player, "Sanguine Glorifier", Zone::Hand);
    cast(&mut game, glorifier, None);
    pass_pair(&mut game);
    reject(&mut game, target(glorifier));
    reject(&mut game, target(friend));
    target_and_finish(&mut game, vampire);
    settle(&mut game);
    assert_eq!(game.object_view(vampire).counters.plus_one, 1);
    attack(&mut game, bird);
    reject(&mut game, target(bird));
    reject(&mut game, target(enemy));
    reject(&mut game, target(vampire));
    target_and_finish(&mut game, friend);
    settle(&mut game);
    assert!(game.object_view(bird).keywords.contains(Keywords::FLYING));
    assert!(game.object_view(friend).keywords.contains(Keywords::FLYING));
    assert!(!game.object_view(enemy).keywords.contains(Keywords::FLYING));
}

#[test]
fn decrees_casting_lock_starts_on_the_affected_players_next_turn() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let decree = put(&mut game, player, "Sphinx's Decree", Zone::Hand);
    let instant = put(&mut game, opponent, "Opt", Zone::Hand);
    let sorcery = put(&mut game, opponent, "Divination", Zone::Hand);
    let creature = put(&mut game, opponent, "Bear Cub", Zone::Hand);
    cast(&mut game, decree, None);
    settle(&mut game);
    act(&mut game, Action::Pass);
    assert!(
        game.legal_actions()
            .contains(&Action::AnnounceCast { card: instant })
    );
    let original_turn = game.state.turn;
    for _ in 0..72 {
        if game.state.turn > original_turn && game.state.step == Step::Main1 {
            break;
        }
        choose(&mut game, |action| {
            matches!(
                action,
                Action::Pass | Action::FinishAttackers | Action::FinishBlockers
            )
        });
    }
    assert_eq!(game.actor(), Some(opponent));
    assert_eq!(game.state.step, Step::Main1);
    game.state.players[opponent.index()].mana = [8; 6];
    for card in [instant, sorcery] {
        reject(&mut game, Action::AnnounceCast { card });
    }
    cast(&mut game, creature, None);
    settle(&mut game);
    assert_eq!(game.object_view(creature).zone, Zone::Battlefield);
}

#[test]
fn trapjaw_exile_requires_the_exact_damaged_source_to_remain_present() {
    let player = Player::P0;
    let enemy = player.other();
    let mut game = scenario(player);
    let tyrant = put(&mut game, player, "Trapjaw Tyrant", Zone::Battlefield);
    let first = put(&mut game, enemy, "Hill Giant", Zone::Battlefield);
    let next = put(&mut game, enemy, "Bear Cub", Zone::Battlefield);
    let friend = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    for (index, id) in [first, next].into_iter().enumerate() {
        let bolt = put(&mut game, player, "Lightning Strike", Zone::Hand);
        cast(&mut game, bolt, Some(Target::Card(tyrant)));
        pass_pair(&mut game);
        reject(&mut game, target(friend));
        target_and_finish(&mut game, id);
        settle(&mut game);
        let expected = if index == 0 {
            Zone::Exile
        } else {
            Zone::Battlefield
        };
        assert_eq!(game.object_view(id).zone, expected);
    }
    assert_eq!(game.object_view(first).zone, Zone::Battlefield);
    assert_eq!(game.object_view(tyrant).zone, Zone::Graveyard);
}
