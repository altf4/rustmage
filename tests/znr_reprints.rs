use rustmage as _;
use rustmage_core::{cards::*, engine::*};

mod support;
use support::*;

const P: Player = Player::P0;
const Q: Player = Player::P1;

fn zone(game: &Game, card: CardId) -> Zone {
    game.object_view(card).zone
}

fn target(card: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(card),
    }
}

fn passes(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn kicker(game: &mut Game, spell: CardId, paid: bool) {
    act(game, Action::AnnounceCast { card: spell });
    act(game, Action::ChooseKicker { pay: paid });
}

fn tap_for(game: &mut Game, card: CardId, color: usize) {
    let player = game.actor().unwrap();
    let mut expected = game.state.players[player.index()].mana;
    expected[color] += 1;
    let mut production = [0; 6];
    production[color] = 1;
    choose(game, |action| {
        matches!(action, Action::TapMana { card: source } if *source == card)
            || matches!(action, Action::ActivateMana { card: source, production: actual, .. }
                if *source == card && *actual == production)
    });
    assert_eq!(game.state.players[player.index()].mana, expected);
    assert!(game.object_view(card).tapped);
}

#[test]
fn disenchant_and_broken_wings_offer_each_printed_target_class() {
    for (spell_name, flying_creature_is_legal) in [("Disenchant", false), ("Broken Wings", true)] {
        for (name, legal) in [
            ("Spare Dagger", true),
            ("Felidar Retreat", true),
            ("Nimana Skydancer", flying_creature_is_legal),
            ("Grizzly Bears", false),
            ("Forest", false),
        ] {
            let mut game = scenario(P);
            let spell = put(&mut game, P, spell_name, Zone::Hand);
            let object = put(&mut game, Q, name, Zone::Battlefield);
            let artifact = put(&mut game, P, "Spare Dagger", Zone::Battlefield);
            act(&mut game, Action::AnnounceCast { card: spell });
            if legal {
                act(&mut game, target(object));
            } else {
                reject(&mut game, target(object));
                act(&mut game, target(artifact));
            }
            pay(&mut game);
            settle(&mut game);
            assert_eq!(
                zone(&game, object),
                if legal {
                    Zone::Graveyard
                } else {
                    Zone::Battlefield
                },
                "{spell_name} with {name}",
            );
        }
    }
}

#[test]
fn felidar_retreat_resolves_either_landfall_mode_and_only_rewards_its_controller() {
    let mut game = scenario(P);
    put(&mut game, P, "Felidar Retreat", Zone::Battlefield);
    let ally = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let enemy = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    let land = put(&mut game, P, "Plains", Zone::Hand);
    act(&mut game, Action::PlayLand { card: land });
    for _ in 0..2 {
        if matches!(game.state.pending, Pending::Modes { .. }) {
            break;
        }
        act(&mut game, Action::Pass);
    }
    assert_eq!(game.actor(), Some(P));
    assert!(
        game.legal_actions()
            .contains(&Action::ChooseMode { mode: 0 })
    );
    assert!(
        game.legal_actions()
            .contains(&Action::ChooseMode { mode: 1 })
    );
    let mut cat_branch = game.clone();
    act(&mut cat_branch, Action::ChooseMode { mode: 0 });
    settle(&mut cat_branch);
    let cats: Vec<_> = cat_branch
        .observe(P)
        .objects
        .into_iter()
        .filter(|object| object.is_token() && object.zone == Zone::Battlefield)
        .collect();
    assert_eq!(cats.len(), 1);
    let cat = &cats[0];
    assert!(cat.has_subtype("Cat") && cat.has_subtype("Beast"));
    assert_eq!(
        (cat.controller, cat.power, cat.toughness, cat.colors),
        (P, 2, 2, 1)
    );
    assert_eq!(cat_branch.counter_count(ally, CounterKind::PlusOne), 0);

    act(&mut game, Action::ChooseMode { mode: 1 });
    settle(&mut game);
    assert_eq!(game.counter_count(ally, CounterKind::PlusOne), 1);
    assert!(
        game.object_view(ally)
            .keywords
            .contains(Keywords::VIGILANCE)
    );
    assert_eq!(game.counter_count(enemy, CounterKind::PlusOne), 0);
    assert!(
        !game
            .object_view(enemy)
            .keywords
            .contains(Keywords::VIGILANCE)
    );
    game.finish_cleanup();
    assert!(
        !game
            .object_view(ally)
            .keywords
            .contains(Keywords::VIGILANCE)
    );
    assert_eq!(game.counter_count(ally, CounterKind::PlusOne), 1);

    let mut opponent_turn = scenario(Q);
    put(&mut opponent_turn, P, "Felidar Retreat", Zone::Battlefield);
    let opposing_land = put(&mut opponent_turn, Q, "Island", Zone::Hand);
    act(
        &mut opponent_turn,
        Action::PlayLand {
            card: opposing_land,
        },
    );
    assert!(opponent_turn.state.stack.is_empty());
}

#[test]
fn into_the_roil_returns_to_the_owner_and_only_the_kicked_cast_draws() {
    for kicked in [false, true] {
        let mut game = scenario(P);
        let spell = put(&mut game, P, "Into the Roil", Zone::Hand);
        let victim = put(&mut game, Q, "Spare Dagger", Zone::Battlefield);
        let land = put(&mut game, Q, "Plains", Zone::Battlefield);
        game.record_control(game.object_ref(victim), P, None);
        kicker(&mut game, spell, kicked);
        reject(&mut game, target(land));
        act(&mut game, target(victim));
        pay(&mut game);
        settle(&mut game);
        assert_eq!(zone(&game, victim), Zone::Hand);
        assert_eq!(game.object_view(victim).owner, Q);
        assert_eq!(
            game.state.players[P.index()].cards_drawn_this_turn,
            u64::from(kicked)
        );
    }
}

#[test]
fn negate_counters_the_noncreature_spell_and_highborn_vampire_resolves_as_a_vanilla_creature() {
    for (name, creature) in [("Highborn Vampire", true), ("Spare Dagger", false)] {
        let mut game = scenario(P);
        let spell = put(&mut game, P, name, Zone::Hand);
        let negate = put(&mut game, Q, "Negate", Zone::Hand);
        cast(&mut game, spell, None);
        act(&mut game, Action::Pass);
        if creature {
            reject(&mut game, Action::AnnounceCast { card: negate });
        } else {
            cast(&mut game, negate, Some(Target::Spell(spell)));
        }
        settle(&mut game);
        assert_eq!(
            zone(&game, spell),
            if creature {
                Zone::Battlefield
            } else {
                Zone::Graveyard
            }
        );
        if creature {
            let vampire = game.object_view(spell);
            assert!(vampire.has_subtype("Vampire") && vampire.has_subtype("Warrior"));
            assert_eq!(stats(&game, spell), (4, 3));
            assert_eq!(vampire.keywords, Keywords::NONE);
            assert!(!game.legal_actions().iter().any(|action| {
                matches!(action, Action::AnnounceActivate { card, .. } if *card == spell)
            }));
        }
    }
}

#[test]
fn feed_the_swarm_requires_an_opposing_creature_or_enchantment_and_loses_its_mana_value() {
    for (name, indestructible) in [
        ("Felidar Retreat", false),
        ("Hill Giant", false),
        ("Hill Giant", true),
    ] {
        let mut game = scenario(P);
        let spell = put(&mut game, P, "Feed the Swarm", Zone::Hand);
        let victim = put(&mut game, Q, name, Zone::Battlefield);
        let ally = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
        let artifact = put(&mut game, Q, "Spare Dagger", Zone::Battlefield);
        if indestructible {
            game.state.objects[victim as usize].gained_keywords = Keywords::INDESTRUCTIBLE;
        }
        act(&mut game, Action::AnnounceCast { card: spell });
        reject(&mut game, target(artifact));
        reject(&mut game, target(ally));
        act(&mut game, target(victim));
        pay(&mut game);
        settle(&mut game);
        assert_eq!(
            zone(&game, victim),
            if indestructible {
                Zone::Battlefield
            } else {
                Zone::Graveyard
            }
        );
        assert_eq!(game.state.players[P.index()].life, 16);
    }
}

#[test]
fn blight_priest_counts_its_controllers_life_gain_events_independently_of_size() {
    let mut game = scenario(P);
    put(&mut game, P, "Marauding Blight-Priest", Zone::Battlefield);
    let first = put(&mut game, P, "Revitalize", Zone::Hand);
    let second = put(&mut game, P, "Revitalize", Zone::Hand);
    let opposing = put(&mut game, Q, "Revitalize", Zone::Hand);
    cast(&mut game, first, None);
    act(&mut game, Action::Pass);
    cast(&mut game, opposing, None);
    passes(&mut game);
    assert_eq!(game.state.players[P.index()].life, 20);
    assert_eq!(game.state.players[Q.index()].life, 23);
    settle(&mut game);
    assert_eq!(game.state.players[Q.index()].life, 22);
    cast(&mut game, second, None);
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].life, 26);
    assert_eq!(game.state.players[Q.index()].life, 21);
}

#[test]
fn nullpriest_reanimates_only_after_kicker_and_keeps_menace_and_lifelink() {
    let mut game = scenario(P);
    let priest = put(&mut game, P, "Nullpriest of Oblivion", Zone::Hand);
    let creature = put(&mut game, P, "Gigantosaurus", Zone::Graveyard);
    let wrong_owner = put(&mut game, Q, "Grizzly Bears", Zone::Graveyard);
    let noncreature = put(&mut game, P, "Forest", Zone::Graveyard);

    let mut ordinary = game.clone();
    kicker(&mut ordinary, priest, false);
    pay(&mut ordinary);
    settle(&mut ordinary);
    assert_eq!(zone(&ordinary, creature), Zone::Graveyard);

    kicker(&mut game, priest, true);
    pay(&mut game);
    passes(&mut game);
    reject(&mut game, target(wrong_owner));
    reject(&mut game, target(noncreature));
    act(&mut game, target(creature));
    settle(&mut game);
    assert_eq!(zone(&game, creature), Zone::Battlefield);
    assert!(
        game.object_view(priest)
            .keywords
            .contains(Keywords::MENACE.union(Keywords::LIFELINK))
    );
}

#[test]
fn vanquish_the_weak_rechecks_current_power_when_it_resolves() {
    let mut game = scenario(P);
    let spell = put(&mut game, P, "Vanquish the Weak", Zone::Hand);
    let victim = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    let huge = put(&mut game, Q, "Gigantosaurus", Zone::Battlefield);
    let boost = put(&mut game, Q, "Giant Growth", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: spell });
    reject(&mut game, target(huge));
    act(&mut game, target(victim));
    pay(&mut game);
    let mut no_boost = game.clone();
    settle(&mut no_boost);
    assert_eq!(zone(&no_boost, victim), Zone::Graveyard);

    act(&mut game, Action::Pass);
    cast(&mut game, boost, Some(Target::Card(victim)));
    settle(&mut game);
    assert_eq!(zone(&game, victim), Zone::Battlefield);
    assert_eq!(stats(&game, victim), (6, 6));
}

#[test]
fn each_basic_produces_its_mana_and_spitfire_lagac_triggers_only_for_own_land_entry() {
    for (color, name) in ["Plains", "Island", "Swamp", "Mountain", "Forest"]
        .into_iter()
        .enumerate()
    {
        for controller in [P, Q] {
            let mut game = scenario(controller);
            let lizard = put(&mut game, P, "Spitfire Lagac", Zone::Battlefield);
            let land = put(&mut game, controller, name, Zone::Hand);
            act(&mut game, Action::PlayLand { card: land });
            settle(&mut game);
            let basic = game.object_view(land);
            assert!(basic.card.is_basic_land() && basic.has_subtype(name) && !basic.tapped);
            assert!(basic.card.info().deck_limit.is_none());
            assert_eq!(stats(&game, lizard), (3, 4));
            assert_eq!(game.state.players[P.index()].life, 20);
            assert_eq!(
                game.state.players[Q.index()].life,
                if controller == P { 19 } else { 20 }
            );
            tap_for(&mut game, land, color);
        }
    }
}

#[test]
fn gnarlid_colony_separates_kicked_entry_from_continuous_countered_creature_trample() {
    for kicked in [false, true] {
        let mut game = scenario(P);
        let colony = put(&mut game, P, "Gnarlid Colony", Zone::Hand);
        let ally = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
        let foe = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
        let charge_only = put(&mut game, P, "Hill Giant", Zone::Battlefield);
        for card in [ally, foe] {
            game.add_counter(card, CounterKind::PlusOne, 1);
        }
        game.add_counter(charge_only, CounterKind::Charge, 1);
        kicker(&mut game, colony, kicked);
        pay(&mut game);
        settle(&mut game);
        assert_eq!(stats(&game, colony), if kicked { (4, 4) } else { (2, 2) });
        assert_eq!(
            game.object_view(colony)
                .keywords
                .contains(Keywords::TRAMPLE),
            kicked
        );
        assert!(game.object_view(ally).keywords.contains(Keywords::TRAMPLE));
        assert!(!game.object_view(foe).keywords.contains(Keywords::TRAMPLE));
        assert!(
            !game
                .object_view(charge_only)
                .keywords
                .contains(Keywords::TRAMPLE)
        );
        game.move_object(colony, Zone::Exile);
        assert!(!game.object_view(ally).keywords.contains(Keywords::TRAMPLE));
    }
}

#[test]
fn rabid_bite_deals_the_controlled_sources_live_power_without_retaliation() {
    let mut game = scenario(P);
    let bite = put(&mut game, P, "Rabid Bite", Zone::Hand);
    let creature = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let victim = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    game.add_counter(creature, CounterKind::PlusOne, 1);
    act(&mut game, Action::AnnounceCast { card: bite });
    reject(&mut game, target(victim));
    act(&mut game, target(creature));
    reject(&mut game, target(creature));
    act(&mut game, target(victim));
    pay(&mut game);
    settle(&mut game);
    assert_eq!(zone(&game, victim), Zone::Graveyard);
    assert_eq!(zone(&game, creature), Zone::Battlefield);
    assert_eq!(game.object_view(creature).damage, 0);
}

#[test]
fn crawling_barrens_grows_even_without_animation_and_keeps_counters_after_cleanup() {
    let mut game = scenario(P);
    let barrens = put(&mut game, P, "Crawling Barrens", Zone::Hand);
    act(&mut game, Action::PlayLand { card: barrens });
    tap_for(&mut game, barrens, 5);
    let ability = Action::AnnounceActivate {
        card: barrens,
        ability: 1,
        counter_payment: Counters::default(),
    };
    for (animate, expected) in [(false, 2), (true, 4)] {
        game.state.players[P.index()].mana = [0, 0, 0, 0, 0, 4];
        act(&mut game, ability.clone());
        pay(&mut game);
        passes(&mut game);
        act(&mut game, Action::ChooseOptional { accept: animate });
        settle(&mut game);
        let land = game.object_view(barrens);
        assert_eq!(land.counters.plus_one, expected);
        assert_eq!(land.kinds & 3, if animate { 3 } else { 2 });
        assert_eq!(land.has_subtype("Elemental"), animate);
        if animate {
            assert_eq!(stats(&game, barrens), (4, 4));
        }
    }
    game.finish_cleanup();
    assert_eq!(game.object_view(barrens).kinds & 3, 2);
    assert_eq!(game.counter_count(barrens, CounterKind::PlusOne), 4);
}
