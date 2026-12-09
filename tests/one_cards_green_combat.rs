use crate::support::*;
use rustmage_core::{cards::*, engine::*};

#[test]
fn one_green_combat_predation_grows_before_fight_even_when_enemy_leaves() {
    let p = Player::P0;
    for leaves in [false, true] {
        let mut game = scenario(p);
        let ally = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
        let foe = put(&mut game, p.other(), "Hill Giant", Zone::Battlefield);
        let source = put(&mut game, p, "Ruthless Predation", Zone::Hand);
        announce(&mut game, source, &[Target::Card(ally), Target::Card(foe)]);
        if leaves {
            game.move_object(foe, Zone::Hand);
        }
        settle(&mut game);
        assert_eq!(stats(&game, ally), (3, 4));
        assert_eq!(game.object_view(ally).damage, if leaves { 0 } else { 3 });
        assert_eq!(
            game.object_view(foe).zone,
            if leaves { Zone::Hand } else { Zone::Graveyard }
        );
        game.finish_cleanup();
        assert_eq!(stats(&game, ally), (2, 2));
    }
}

#[test]
fn one_green_combat_engulfer_can_block_fliers_but_fliers_cannot_block_it() {
    let p = Player::P1;
    let mut game = scenario(p);
    let source = put(&mut game, p, "Skyscythe Engulfer", Zone::Battlefield);
    let flyer = put(&mut game, p.other(), "Serra Angel", Zone::Battlefield);
    let ground = put(&mut game, p.other(), "Grizzly Bears", Zone::Battlefield);
    assert!(
        game.object_view(source)
            .keywords
            .contains(Keywords::REACH.union(Keywords::TRAMPLE))
    );
    assert!(!game.can_block_pair(flyer, source));
    assert!(game.can_block_pair(ground, source));
    let mut their_turn = game.clone();
    their_turn.state.active = p.other();
    assert!(their_turn.can_block_pair(source, flyer));
    let loses_abilities = put(&mut game, p, "Witness Protection", Zone::Hand);
    cast(&mut game, loses_abilities, Some(Target::Card(flyer)));
    settle(&mut game);
    assert!(game.can_block_pair(flyer, source));
}

#[test]
fn one_green_combat_battle_chair_attaches_its_rebel_and_equips_for_seven() {
    let p = Player::P1;
    let mut game = scenario(p);
    let source = put(&mut game, p, "Sylvok Battle-Chair", Zone::Hand);
    let ally = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    let foe = put(&mut game, p.other(), "Grizzly Bears", Zone::Battlefield);
    cast(&mut game, source, None);
    settle(&mut game);
    let rebel = game.object_view(source).attached_to.unwrap();
    let token = game.object_view(rebel.card);
    assert!(token.is_token() && token.has_subtype("Rebel"));
    assert_eq!((token.power, token.toughness, token.colors), (6, 6, 8));
    assert!(token.keywords.contains(Keywords::TRAMPLE));

    game.state.players[p.index()].mana = [0, 0, 0, 0, 2, 5];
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
            target: Target::Card(foe),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(ally),
        },
    );
    pay(&mut game);
    assert_eq!(game.state.players[p.index()].mana, [0; 6]);
    settle(&mut game);
    assert_eq!(
        game.object_view(source).attached_to,
        Some(game.object_ref(ally))
    );
    assert_eq!(stats(&game, ally), (6, 6));
    assert!(game.object_view(ally).keywords.contains(Keywords::TRAMPLE));
    assert_eq!(stats(&game, rebel.card), (2, 2));
}

#[test]
fn one_green_combat_thrun_and_reprinted_growth_check_color_controller_and_expiry() {
    let p = Player::P0;
    let mut game = scenario(p.other());
    let source = put(&mut game, p, "Thrun, Breaker of Silence", Zone::Battlefield);
    let shock = put(&mut game, p.other(), "Shock", Zone::Hand);
    let growth = put(&mut game, p.other(), "Titanic Growth", Zone::Hand);
    assert_eq!(
        game.object_view(growth).card.info().oracle_id,
        Some("61e09dd9-7870-48c2-9177-d6abc3162692")
    );
    assert!(
        !game
            .object_view(source)
            .keywords
            .contains(Keywords::INDESTRUCTIBLE)
    );
    let mut illegal = game.clone();
    act(&mut illegal, Action::AnnounceCast { card: shock });
    reject(
        &mut illegal,
        Action::ChooseTarget {
            target: Target::Card(source),
        },
    );
    cast(&mut game, growth, Some(Target::Card(source)));
    settle(&mut game);
    assert_eq!(stats(&game, source), (9, 9));
    game.finish_cleanup();
    assert_eq!(stats(&game, source), (5, 5));
    assert!(
        game.object_view(source)
            .keywords
            .contains(Keywords::TRAMPLE.union(Keywords::INDESTRUCTIBLE))
    );

    let mut cast_thrun = scenario(p);
    let source = put(&mut cast_thrun, p, "Thrun, Breaker of Silence", Zone::Hand);
    let counter = put(&mut cast_thrun, p.other(), "Essence Scatter", Zone::Hand);
    cast(&mut cast_thrun, source, None);
    act(&mut cast_thrun, Action::Pass);
    cast(&mut cast_thrun, counter, Some(Target::Spell(source)));
    settle(&mut cast_thrun);
    assert_eq!(cast_thrun.object_view(source).zone, Zone::Battlefield);
}

#[test]
fn one_green_combat_tyvars_stand_pays_x_and_preserves_keywords_at_zero() {
    let p = Player::P1;
    let protections = Keywords::HEXPROOF.union(Keywords::INDESTRUCTIBLE);
    for x in [0, 3] {
        let mut game = scenario(p);
        let source = put(&mut game, p, "Tyvar's Stand", Zone::Hand);
        let ally = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
        let foe = put(&mut game, p.other(), "Hill Giant", Zone::Battlefield);
        act(&mut game, Action::AnnounceCast { card: source });
        act(&mut game, Action::ChooseX { value: x });
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(foe),
            },
        );
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(ally),
            },
        );
        pay(&mut game);
        settle(&mut game);
        let size = i128::from(2 + x);
        assert_eq!(stats(&game, ally), (size, size));
        assert!(game.object_view(ally).keywords.contains(protections));
        game.finish_cleanup();
        assert_eq!(stats(&game, ally), (2, 2));
        assert!(!game.object_view(ally).keywords.intersects(protections));
    }
}
