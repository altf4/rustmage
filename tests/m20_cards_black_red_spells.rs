//! Black and red Core Set 2020 spells and Aura interactions.

use crate::support::*;
use rustmage as _;
use rustmage_core::{
    cards::*,
    engine::{characteristic_layers::AnimationTypeMode, *},
};

const P: Player = Player::P0;
const Q: Player = Player::P1;

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn cast_named(game: &mut Game, name: &str, target: Option<Target>) -> CardId {
    let spell = put(game, P, name, Zone::Hand);
    cast(game, spell, target);
    spell
}

#[test]
fn act_of_treason_untaps_and_grants_haste_until_control_expires() {
    let mut game = scenario(P);
    let target = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    game.state.objects[target as usize].tapped = true;
    cast_named(&mut game, "Act of Treason", Some(Target::Card(target)));
    settle(&mut game);
    assert_eq!(game.object_view(target).controller, P);
    assert!(!game.object_view(target).tapped);
    assert!(game.keywords(target).contains(Keywords::HASTE));
    game.finish_cleanup();
    assert_eq!(game.object_view(target).controller, Q);
    assert!(!game.keywords(target).contains(Keywords::HASTE));
}

#[test]
fn agonizing_syphon_still_gains_life_if_damage_is_prevented() {
    let mut game = scenario(P);
    let target = put(&mut game, Q, "Shivan Dragon", Zone::Battlefield);
    game.add_counter(target, CounterKind::Shield, 1);
    cast_named(&mut game, "Agonizing Syphon", Some(Target::Card(target)));
    settle(&mut game);
    assert_eq!(game.object_view(target).damage, 0);
    assert_eq!(game.counter_count(target, CounterKind::Shield), 0);
    assert_eq!(game.state.players[P.index()].life, 23);
}

#[test]
fn flame_sweep_excludes_only_its_controllers_flying_creatures() {
    let mut game = scenario(P);
    let own_flying = put(&mut game, P, "Healer's Hawk", Zone::Battlefield);
    let their_flying = put(&mut game, Q, "Healer's Hawk", Zone::Battlefield);
    let own_ground = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let their_ground = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    cast_named(&mut game, "Flame Sweep", None);
    settle(&mut game);
    assert!(game.on_battlefield(own_flying));
    assert_eq!(game.object_view(own_flying).damage, 0);
    assert_eq!(game.object_view(own_ground).zone, Zone::Graveyard);
    assert_eq!(game.object_view(their_flying).zone, Zone::Graveyard);
    assert_eq!(game.object_view(their_ground).damage, 2);
}

#[test]
fn fry_and_noxious_grasp_use_different_color_filters() {
    let mut game = scenario(P);
    let blue = put(&mut game, Q, "Aegis Turtle", Zone::Battlefield);
    let green = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    let cancel = put(&mut game, Q, "Cancel", Zone::Hand);
    let fry = put(&mut game, P, "Fry", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: fry });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(green),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(blue),
        },
    );
    pay(&mut game);
    act(&mut game, Action::Pass);
    cast(&mut game, cancel, Some(Target::Spell(fry)));
    settle(&mut game);
    assert_eq!(game.object_view(blue).zone, Zone::Graveyard);

    let grasp = put(&mut game, P, "Noxious Grasp", Zone::Hand);
    let blue = put(&mut game, Q, "Aegis Turtle", Zone::Battlefield);
    game.state.objects[green as usize].gained_keywords = Keywords::INDESTRUCTIBLE;
    act(&mut game, Action::AnnounceCast { card: grasp });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(blue),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(green),
        },
    );
    pay(&mut game);
    settle(&mut game);
    assert!(game.on_battlefield(green));
    assert_eq!(game.state.players[P.index()].life, 21);
}

#[test]
fn dark_remedy_expires_and_engulfing_eruption_deals_exactly_five() {
    let mut game = scenario(P);
    let ally = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    cast_named(&mut game, "Dark Remedy", Some(Target::Card(ally)));
    settle(&mut game);
    assert_eq!(stats(&game, ally), (3, 5));
    game.finish_cleanup();
    assert_eq!(stats(&game, ally), (2, 2));

    let mut burn = scenario(P);
    let dragon = put(&mut burn, Q, "Shivan Dragon", Zone::Battlefield);
    let spell = put(&mut burn, P, "Engulfing Eruption", Zone::Hand);
    act(&mut burn, Action::AnnounceCast { card: spell });
    reject(
        &mut burn,
        Action::ChooseTarget {
            target: Target::Player(Q),
        },
    );
    act(
        &mut burn,
        Action::ChooseTarget {
            target: Target::Card(dragon),
        },
    );
    pay(&mut burn);
    settle(&mut burn);
    assert_eq!(burn.object_view(dragon).zone, Zone::Graveyard);
}

#[test]
fn reckless_air_strike_requires_a_target_of_the_selected_mode() {
    let mut start = scenario(P);
    let flyer = put(&mut start, Q, "Healer's Hawk", Zone::Battlefield);
    let artifact = put(&mut start, Q, "Short Bow", Zone::Battlefield);
    let spell = put(&mut start, P, "Reckless Air Strike", Zone::Hand);
    // The green bear checks the nonflying exclusion independently of the artifact mode.
    let nonflying = put(&mut start, Q, "Bear Cub", Zone::Battlefield);
    for (mode, valid, invalid) in [(0, flyer, nonflying), (1, artifact, flyer)] {
        let mut game = start.clone();
        act(&mut game, Action::AnnounceCast { card: spell });
        act(&mut game, Action::ChooseMode { mode });
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(invalid),
            },
        );
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(valid),
            },
        );
        pay(&mut game);
        settle(&mut game);
        assert_eq!(game.object_view(valid).zone, Zone::Graveyard);
        assert!(game.on_battlefield(invalid));
    }
}

#[test]
fn reduce_to_ashes_exiles_later_death_even_when_its_damage_was_prevented() {
    let mut game = scenario(P);
    let target = put(&mut game, Q, "Shivan Dragon", Zone::Battlefield);
    game.add_counter(target, CounterKind::Shield, 1);
    cast_named(&mut game, "Reduce to Ashes", Some(Target::Card(target)));
    settle(&mut game);
    assert_eq!(game.object_view(target).damage, 0);
    assert_eq!(game.counter_count(target, CounterKind::Shield), 0);
    cast_named(&mut game, "Murder", Some(Target::Card(target)));
    settle(&mut game);
    assert_eq!(game.object_view(target).zone, Zone::Exile);
}

#[test]
fn legion_s_end_follows_an_animated_artifacts_name_to_noncreature_cards() {
    let mut game = scenario(P);
    let targeted = put(&mut game, Q, "Candy Trail", Zone::Battlefield);
    let stationary = put(&mut game, Q, "Candy Trail", Zone::Battlefield);
    let hand = put(&mut game, Q, "Candy Trail", Zone::Hand);
    let graveyard = put(&mut game, Q, "Candy Trail", Zone::Graveyard);
    let revealed = put(&mut game, Q, "Forest", Zone::Hand);
    let original = game.object_ref(targeted);
    game.change_object_form(
        original,
        AnimationSpec {
            artifact: true,
            creature_types: AnimationCreatureTypes::Named(&["Golem"]),
            base: Some((2, 2)),
            keywords: Keywords::NONE,
            duration: AnimationDuration::EndOfTurn,
        },
        AnimationTypeMode::PreserveCardTypes,
    );
    assert!(game.is_creature(targeted));
    cast_named(&mut game, "Legion's End", Some(Target::Card(targeted)));
    settle(&mut game);
    for id in [targeted, hand, graveyard] {
        assert_eq!(game.object_view(id).zone, Zone::Exile);
    }
    assert!(game.on_battlefield(stationary));
    assert!(
        game.observe(P)
            .known_hand
            .contains(&game.object_ref(revealed))
    );
}

#[test]
fn thought_distortion_reveals_the_whole_hand_even_with_no_eligible_cards() {
    let mut game = scenario(P);
    let kept = put(&mut game, Q, "Forest", Zone::Hand);
    let creature = put(&mut game, Q, "Bear Cub", Zone::Hand);
    let cancel = put(&mut game, Q, "Cancel", Zone::Hand);
    let spell = cast_named(&mut game, "Thought Distortion", Some(Target::Player(Q)));
    act(&mut game, Action::Pass);
    cast(&mut game, cancel, Some(Target::Spell(spell)));
    settle(&mut game);
    assert_eq!(game.object_view(cancel).zone, Zone::Exile);
    for id in [kept, creature] {
        assert_eq!(game.object_view(id).zone, Zone::Hand);
        assert!(game.observe(P).known_hand.contains(&game.object_ref(id)));
    }

    let mut empty_match = scenario(P);
    let land = put(&mut empty_match, Q, "Forest", Zone::Hand);
    cast_named(
        &mut empty_match,
        "Thought Distortion",
        Some(Target::Player(Q)),
    );
    settle(&mut empty_match);
    assert_eq!(empty_match.object_view(land).zone, Zone::Hand);
    assert!(
        empty_match
            .observe(P)
            .known_hand
            .contains(&empty_match.object_ref(land))
    );
}

#[test]
fn disentomb_gravedigger_and_gravewaker_differ_in_targeting_and_destination() {
    for (name, destination) in [
        ("Disentomb", Zone::Hand),
        ("Gravedigger", Zone::Hand),
        ("Gravewaker", Zone::Battlefield),
    ] {
        let mut game = scenario(P);
        let ally = put(&mut game, P, "Bear Cub", Zone::Graveyard);
        let enemy = put(&mut game, Q, "Bear Cub", Zone::Graveyard);
        let actor = if name == "Gravewaker" {
            put(&mut game, P, name, Zone::Battlefield)
        } else {
            put(&mut game, P, name, Zone::Hand)
        };
        if name == "Gravedigger" {
            cast(&mut game, actor, None);
            pass_pair(&mut game);
        } else if name == "Gravewaker" {
            assert!(game.keywords(actor).contains(Keywords::FLYING));
            act(
                &mut game,
                Action::AnnounceActivate {
                    card: actor,
                    ability: 0,
                    counter_payment: Counters::default(),
                },
            );
        } else {
            act(&mut game, Action::AnnounceCast { card: actor });
        }
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(enemy),
            },
        );
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(ally),
            },
        );
        if matches!(game.state.pending, Pending::PayCosts { .. }) {
            pay(&mut game);
        }
        if name == "Gravedigger" {
            pass_pair(&mut game);
            let mut declined = game.clone();
            act(&mut declined, Action::ChooseOptional { accept: false });
            assert_eq!(declined.object_view(ally).zone, Zone::Graveyard);
            act(&mut game, Action::ChooseOptional { accept: true });
        }
        settle(&mut game);
        assert_eq!(game.object_view(ally).zone, destination, "{name}");
        if name == "Gravewaker" {
            assert!(game.object_view(ally).tapped);
        }
        assert_eq!(game.object_view(enemy).zone, Zone::Graveyard);
    }
}

#[test]
fn maniacal_rage_grows_the_enchanted_creature_and_makes_it_unable_to_block() {
    let mut game = scenario(P);
    let enemy = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    let attacker = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let aura = cast_named(&mut game, "Maniacal Rage", Some(Target::Card(enemy)));
    settle(&mut game);
    assert_eq!(
        game.object_view(aura).attached_to,
        Some(game.object_ref(enemy))
    );
    assert_eq!(stats(&game, enemy), (4, 4));
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    act(&mut game, Action::Attack { card: attacker });
    act(&mut game, Action::FinishAttackers);
    pass_pair(&mut game);
    reject(
        &mut game,
        Action::Block {
            blocker: enemy,
            attacker,
        },
    );
}

#[test]
fn unholy_indenture_returns_the_enchanted_creature_to_its_auras_controller_with_a_counter() {
    let mut game = scenario(P);
    let creature = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    let aura = cast_named(&mut game, "Unholy Indenture", Some(Target::Card(creature)));
    settle(&mut game);
    assert_eq!(
        game.object_view(aura).attached_to,
        Some(game.object_ref(creature))
    );
    cast_named(&mut game, "Murder", Some(Target::Card(creature)));
    pass_pair(&mut game);
    assert_eq!(game.object_view(aura).zone, Zone::Graveyard);
    let corpse = game.object_ref(creature);
    settle(&mut game);
    let returned = game.object_view(creature);
    assert_ne!(returned.reference, corpse);
    assert_eq!((returned.owner, returned.controller), (Q, P));
    assert_eq!(returned.zone, Zone::Battlefield);
    assert_eq!(game.counter_count(creature, CounterKind::PlusOne), 1);
    assert_eq!(stats(&game, creature), (3, 3));
}
