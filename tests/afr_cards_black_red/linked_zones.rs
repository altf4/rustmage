use crate::{dungeon_entries::reach_dungeon_choice, pass_pair, replay_observed_choice, support::*};
use rustmage_core::{
    cards::{Card, CounterKind, Counters},
    engine::*,
};

const CUBE: Card = Card::from_catalogue_id(8526);
const WIGHT: Card = Card::from_catalogue_id(8547);
const FLAMESKULL: Card = Card::from_catalogue_id(8563);
const SPHERE: Card = Card::from_catalogue_id(8542);
const ZOMBIE_OGRE: Card = Card::from_catalogue_id(8549);
const WISH: Card = Card::from_catalogue_id(8586);
const POWER_WORD_KILL: Card = Card::from_catalogue_id(8535);

#[test]
fn engulf_distinguishes_controller_and_ooze_then_dissolve_requires_the_exact_exiled_creature() {
    let player = Player::P1;
    let enemy = player.other();
    let mut root = scenario(player);
    let own = spawn(&mut root, player, WIGHT, Zone::Battlefield);
    let target = spawn(&mut root, enemy, WIGHT, Zone::Battlefield);
    let ooze = spawn(&mut root, enemy, CUBE, Zone::Battlefield);
    let cube = spawn(&mut root, player, CUBE, Zone::Hand);
    let destroy = spawn(&mut root, player, POWER_WORD_KILL, Zone::Hand);
    let outsider = spawn(&mut root, enemy, WIGHT, Zone::Exile);
    cast(&mut root, cube, None);
    pass_pair(&mut root);
    for id in [own, ooze, cube] {
        reject(
            &mut root,
            Action::ChooseTarget {
                target: Target::Card(id),
            },
        );
    }
    replay_observed_choice(
        &mut root,
        Action::ChooseTarget {
            target: Target::Card(target),
        },
    );
    settle(&mut root);
    let exiled = root.object_ref(target);
    assert_eq!(root.object_view(target).zone, Zone::Exile);
    act(
        &mut root,
        Action::AnnounceActivate {
            card: cube,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    reject(&mut root, Action::ChooseX { value: 1 });
    replay_observed_choice(&mut root, Action::ChooseX { value: 2 });
    reject(
        &mut root,
        Action::ChooseTarget {
            target: Target::Card(outsider),
        },
    );
    act(
        &mut root,
        Action::ChooseTarget {
            target: Target::Card(target),
        },
    );
    pay(&mut root);
    for remove_source in [false, true] {
        let mut game = root.clone();
        if remove_source {
            cast(&mut game, destroy, Some(Target::Card(cube)));
        }
        settle(&mut game);
        let view = game.observe(enemy);
        let permanent = view.objects.iter().find(|o| o.id == target).unwrap();
        assert_ne!(permanent.reference, exiled);
        assert_eq!(
            permanent.zone,
            if remove_source {
                Zone::Battlefield
            } else {
                Zone::Graveyard
            }
        );
        assert_eq!(permanent.owner, enemy);
        if remove_source {
            assert!(permanent.tapped);
            assert_eq!(permanent.controller, enemy);
        }
        assert_eq!(game.object_view(outsider).zone, Zone::Exile);
    }
}

#[test]
fn a_dead_flameskull_and_the_exiled_land_share_one_play_across_both_seats() {
    for player in [Player::P1, Player::P0] {
        let mut root = scenario(player);
        let skull = spawn(&mut root, player, FLAMESKULL, Zone::Battlefield);
        let top = put(&mut root, player, "Mountain", Zone::Library);
        let kill = spawn(&mut root, player, POWER_WORD_KILL, Zone::Hand);
        cast(&mut root, kill, Some(Target::Card(skull)));
        settle(&mut root);
        let owner = root.observe(player);
        let grant = &owner.paid_exile_allowances[0];
        assert_eq!(
            grant.objects,
            [root.object_ref(skull), root.object_ref(top)]
        );
        assert_eq!(grant.remaining, 1);
        assert_eq!(grant.expiry, ExilePlayExpiry::EndOfNextTurn);
        assert_eq!(
            owner.paid_exile_allowances,
            root.observe(player.other()).paid_exile_allowances
        );
        let land_action = Action::PlayExileAllowanceLand {
            object: root.object_ref(top),
            allowance: grant.id,
        };
        let skull_action = Action::AnnounceExileAllowance {
            object: root.object_ref(skull),
            allowance: grant.id,
            face: CastFace::Normal,
            flash_surcharge: false,
        };
        let mut land = root.clone();
        replay_observed_choice(&mut land, land_action.clone());
        assert_eq!(land.object_view(top).zone, Zone::Battlefield);
        reject(&mut land, skull_action.clone());
        replay_observed_choice(&mut root, skull_action);
        pay(&mut root);
        settle(&mut root);
        assert_eq!(root.object_view(skull).zone, Zone::Battlefield);
        assert!(root.observe(player).paid_exile_allowances.is_empty());
        reject(&mut root, land_action);
    }
}

#[test]
fn sphere_uses_its_void_count_on_both_battlefields_and_both_graveyards_at_its_controllers_upkeep() {
    let player = Player::P0;
    let enemy = player.other();
    let mut root = scenario(player);
    let sphere = spawn(&mut root, player, SPHERE, Zone::Hand);
    let ally = spawn(&mut root, player, WIGHT, Zone::Battlefield);
    let dead_ally = spawn(&mut root, player, WIGHT, Zone::Graveyard);
    let dead_enemy = spawn(&mut root, enemy, WIGHT, Zone::Graveyard);
    let expensive = spawn(&mut root, enemy, CUBE, Zone::Battlefield);
    let walker = put(
        &mut root,
        enemy,
        "Ajani, Caller of the Pride",
        Zone::Battlefield,
    );
    root.set_counters(walker, Counters::of(CounterKind::Loyalty, 4));
    let spell = spawn(&mut root, enemy, POWER_WORD_KILL, Zone::Graveyard);
    let land = put(&mut root, player, "Forest", Zone::Battlefield);
    act(&mut root, Action::AnnounceCast { card: sphere });
    for amount in [2, 3] {
        let mut game = root.clone();
        replay_observed_choice(&mut game, Action::ChooseX { value: amount });
        pay(&mut game);
        settle(&mut game);
        assert_eq!(
            game.counter_count(sphere, CounterKind::Void),
            u64::from(amount)
        );
        game.begin_step(Step::Upkeep);
        game.give_priority();
        game.prepare_triggers();
        settle(&mut game);
        for id in [sphere, ally, dead_ally, dead_enemy] {
            assert_eq!(game.object_view(id).zone, Zone::Exile);
        }
        assert_eq!(
            game.object_view(walker).zone,
            if amount == 3 {
                Zone::Exile
            } else {
                Zone::Battlefield
            }
        );
        assert_eq!(game.object_view(expensive).zone, Zone::Battlefield);
        assert_eq!(game.object_view(spell).zone, Zone::Graveyard);
        assert_eq!(game.object_view(land).zone, Zone::Battlefield);
    }
}

#[test]
fn an_opposing_death_can_start_the_ogres_dungeon_but_an_uneventful_turn_cannot() {
    let player = Player::P1;
    let mut root = scenario(player);
    spawn(&mut root, player, ZOMBIE_OGRE, Zone::Battlefield);
    let victim = put(
        &mut root,
        player.other(),
        "Grizzly Bears",
        Zone::Battlefield,
    );
    let destroy = spawn(&mut root, player, POWER_WORD_KILL, Zone::Hand);
    for died in [false, true] {
        let mut game = root.clone();
        if died {
            cast(&mut game, destroy, Some(Target::Card(victim)));
            settle(&mut game);
        }
        game.state.step = Step::Main2;
        pass_pair(&mut game);
        if died {
            reach_dungeon_choice(&mut game, player);
            let dungeon = Card::from_catalogue_id(8693);
            replay_observed_choice(&mut game, Action::ChooseDungeon { dungeon });
            settle(&mut game);
            assert_eq!(
                game.observe(player.other()).dungeons.unwrap()[player.index()]
                    .current
                    .unwrap()
                    .dungeon,
                dungeon
            );
        }
        let view = game.observe(player);
        assert!(view.stack.is_empty());
        assert_eq!(
            view.players[player.index()].life,
            if died { 21 } else { 20 }
        );
        assert!(view.dungeon_choice.is_none());
    }
}

#[test]
fn a_wish_offers_one_owned_outside_play_and_only_reveals_the_selected_card_on_play() {
    let player = Player::P1;
    let mut pools = [Vec::new(), Vec::new()];
    pools[player.index()] = vec![Card::Shock, Card::Mountain];
    let configured = Game::new_with_outside(
        Config {
            decks: [vec![Card::Forest; 60], vec![Card::Forest; 60]],
            seed: 42,
            starting_player: player,
            deck_rules: DeckRules::Constructed,
        },
        OutsideGameConfig {
            mode: OutsideGameMode::ConstructedSideboard,
            pools,
        },
    )
    .unwrap();
    let mut root = scenario(player);
    root.state.outside_game = configured.state.outside_game;
    let wish = spawn(&mut root, player, WISH, Zone::Hand);
    cast(&mut root, wish, None);
    settle(&mut root);
    assert_eq!(
        root.observe(player.other()).players[player.index()].outside_plays_remaining,
        1
    );
    for (index, card) in [(0, Card::Shock), (1, Card::Mountain)] {
        let mut game = root.clone();
        let select = Action::SelectGrantedOutsidePlay {
            selection: outside_choices::Selection::Pool(index),
        };
        replay_observed_choice(&mut game, select.clone());
        let hidden = game.observe(player.other());
        assert!(hidden.actions.is_empty());
        assert!(hidden.owned_outside.is_none());
        assert!(hidden.objects.iter().all(|o| o.card != card));
        let mut cancel = game.clone();
        act(&mut cancel, Action::CancelOutsideSourcePlay);
        assert_eq!(cancel.snapshot(), root.snapshot());
        if index == 0 {
            act(
                &mut game,
                Action::AnnounceSelectedOutsideSpell {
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
            pay(&mut game);
            settle(&mut game);
            assert_eq!(
                game.observe(player.other()).players[player.other().index()].life,
                18
            );
        } else {
            act(&mut game, Action::PlaySelectedOutsideLand);
        }
        let public = game.observe(player.other());
        assert!(public.objects.iter().any(|o| o.card == card
            && o.zone
                == if index == 0 {
                    Zone::Graveyard
                } else {
                    Zone::Battlefield
                }));
        assert_eq!(public.players[player.index()].outside_plays_remaining, 0);
        reject(&mut game, select);
    }
}
