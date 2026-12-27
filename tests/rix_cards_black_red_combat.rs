//! Printed Rivals combat, Enrage, and Raid.
use crate::support::*;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn cast_named(game: &mut Game, name: &str, target: Option<Target>) -> CardId {
    let card = put(game, P, name, Zone::Hand);
    cast(game, card, target);
    card
}

fn select_target(game: &mut Game, target: Target) {
    act(game, Action::ChooseTarget { target });
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
}

fn attack(game: &mut Game, card: CardId) {
    game.state.objects[card as usize].summoning_sick = false;
    game.begin_step(Step::BeginCombat);
    game.give_priority();
    pass_pair(game);
    act(game, Action::Attack { card });
    act(game, Action::FinishAttackers);
}

#[test]
fn bravado_modes_require_their_printed_targets_and_grant_distinct_keywords() {
    for (mode, keyword) in [(0, Keywords::FIRST_STRIKE), (1, Keywords::DOUBLE_STRIKE)] {
        let mut game = scenario(P);
        let creature = put(&mut game, P, "Bear Cub", Zone::Battlefield);
        let pirate = put(&mut game, Q, "Goblin Trailblazer", Zone::Battlefield);
        let card = put(&mut game, P, "Buccaneer's Bravado", Zone::Hand);
        act(&mut game, Action::AnnounceCast { card });
        act(&mut game, Action::ChooseMode { mode });
        if mode == 1 {
            reject(
                &mut game,
                Action::ChooseTarget {
                    target: Target::Card(creature),
                },
            );
        }
        let target = if mode == 0 { creature } else { pirate };
        let before = stats(&game, target);
        select_target(&mut game, Target::Card(target));
        pay(&mut game);
        settle(&mut game);
        assert_eq!(stats(&game, target), (before.0 + 1, before.1 + 1));
        assert!(game.keywords(target).contains(keyword));
    }
}

#[test]
fn charging_tuskodon_doubles_only_the_combat_damage_to_a_player() {
    let mut game = scenario(P);
    let attacker = put(&mut game, P, "Charging Tuskodon", Zone::Battlefield);
    let blocker = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    attack(&mut game, attacker);
    pass_pair(&mut game);
    act(&mut game, Action::Block { blocker, attacker });
    act(&mut game, Action::FinishBlockers);
    pass_pair(&mut game);
    if game.state.pending == Pending::Damage {
        choose(&mut game, |action| {
            matches!(action, Action::AssignDamage { amount: 3, .. })
        });
    }
    assert_eq!(game.observe(P).players[Q.index()].life, 18);
    assert_eq!(game.object_view(blocker).zone, Zone::Graveyard);
    assert_eq!(game.object_view(attacker).damage, 3);
}

#[test]
fn mutiny_uses_the_exact_dinosaur_hunter_as_its_damage_source() {
    let mut game = scenario(P);
    let hunter = put(&mut game, Q, "Dinosaur Hunter", Zone::Battlefield);
    let dinosaur = put(&mut game, Q, "Orazca Raptor", Zone::Battlefield);
    let friendly = put(&mut game, P, "Orazca Raptor", Zone::Battlefield);
    let mutiny = put(&mut game, P, "Mutiny", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: mutiny });
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(hunter),
        },
    );
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(hunter),
        },
    );
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(friendly),
        },
    );
    select_target(&mut game, Target::Card(dinosaur));
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(dinosaur).zone, Zone::Graveyard);
    assert_eq!(game.object_view(hunter).damage, 0);
    assert_eq!(game.object_view(friendly).damage, 0);
}

#[test]
fn dire_fleet_poisoner_can_flash_in_and_only_boost_an_attacking_pirate() {
    let mut game = scenario(P);
    let pirate = put(&mut game, P, "Goblin Trailblazer", Zone::Battlefield);
    let onlooker = put(&mut game, P, "Brazen Freebooter", Zone::Battlefield);
    let swamps = [0, 1].map(|_| put(&mut game, P, "Swamp", Zone::Battlefield));
    attack(&mut game, pirate);
    for card in swamps {
        act(&mut game, Action::TapMana { card });
    }
    let poisoner = cast_named(&mut game, "Dire Fleet Poisoner", None);
    pass_pair(&mut game);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(onlooker),
        },
    );
    select_target(&mut game, Target::Card(pirate));
    settle(&mut game);
    assert_eq!(stats(&game, pirate), (3, 2));
    assert!(game.keywords(pirate).contains(Keywords::DEATHTOUCH));
    assert!(
        game.keywords(poisoner)
            .contains(Keywords::FLASH.union(Keywords::DEATHTOUCH))
    );
}

#[test]
fn forerunner_of_the_empire_tutors_then_may_damage_each_creature() {
    let mut game = scenario(P);
    let chosen = put(&mut game, P, "Orazca Raptor", Zone::Library);
    put(&mut game, P, "Forest", Zone::Library);
    let foreign = put(&mut game, Q, "Charging Tuskodon", Zone::Battlefield);
    let source = cast_named(&mut game, "Forerunner of the Empire", None);
    pass_pair(&mut game);
    pass_pair(&mut game);
    act(&mut game, Action::ChooseOptional { accept: true });
    act(&mut game, Action::ChooseSearch { card: chosen });
    if game.legal_actions().contains(&Action::FinishSearch) {
        act(&mut game, Action::FinishSearch);
    }
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].library.last(), Some(&chosen));
    let new_dinosaur = cast_named(&mut game, "Orazca Raptor", None);
    pass_pair(&mut game);
    pass_pair(&mut game);
    let mut declined = game.clone();
    act(&mut declined, Action::ChooseOptional { accept: false });
    act(&mut game, Action::ChooseOptional { accept: true });
    settle(&mut game);
    settle(&mut declined);
    for card in [source, foreign, new_dinosaur] {
        assert_eq!(game.object_view(card).damage, 1);
        assert_eq!(declined.object_view(card).damage, 0);
    }
}

#[test]
fn reckless_rage_can_leave_only_one_target_and_enrage_fires_for_actual_damage() {
    let mut game = scenario(P);
    let enemy = put(&mut game, Q, "Orazca Raptor", Zone::Battlefield);
    let enrage = put(&mut game, P, "Frilled Deathspitter", Zone::Battlefield);
    let spell = put(&mut game, P, "Reckless Rage", Zone::Hand);
    announce(
        &mut game,
        spell,
        &[Target::Card(enemy), Target::Card(enrage)],
    );
    game.move_object(enemy, Zone::Exile);
    pass_pair(&mut game);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(P),
        },
    );
    select_target(&mut game, Target::Player(Q));
    settle(&mut game);
    assert_eq!(game.object_view(enrage).zone, Zone::Graveyard);
    assert_eq!(game.object_view(enemy).zone, Zone::Exile);
    assert_eq!(game.state.players[Q.index()].life, 18);
}

#[test]
fn goblin_trailblazer_requires_two_eligible_blockers() {
    let mut game = scenario(P);
    let attacker = put(&mut game, P, "Goblin Trailblazer", Zone::Battlefield);
    let first = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    let second = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    attack(&mut game, attacker);
    pass_pair(&mut game);
    act(
        &mut game,
        Action::Block {
            blocker: first,
            attacker,
        },
    );
    reject(&mut game, Action::FinishBlockers);
    act(
        &mut game,
        Action::Block {
            blocker: second,
            attacker,
        },
    );
    act(&mut game, Action::FinishBlockers);
}

#[test]
fn tilonallis_crown_damages_its_current_bearer_and_triggers_enrage() {
    let mut game = scenario(P);
    let raptor = put(&mut game, P, "Needletooth Raptor", Zone::Battlefield);
    let enemy = put(&mut game, Q, "Charging Tuskodon", Zone::Battlefield);
    let aura = cast_named(&mut game, "Tilonalli's Crown", Some(Target::Card(raptor)));
    pass_pair(&mut game);
    assert_eq!(
        game.object_view(aura).attached_to,
        Some(game.object_ref(raptor))
    );
    assert_eq!(stats(&game, raptor), (5, 2));
    assert!(game.keywords(raptor).contains(Keywords::TRAMPLE));
    pass_pair(&mut game);
    assert_eq!(game.object_view(raptor).damage, 1);
    select_target(&mut game, Target::Card(enemy));
    settle(&mut game);
    assert_eq!(game.object_view(enemy).zone, Zone::Graveyard);
}

#[test]
fn see_red_checks_actual_attack_history_alongside_the_raid_entry() {
    for attacked in [true, false] {
        let mut game = scenario(P);
        let host = put(&mut game, P, "Bear Cub", Zone::Battlefield);
        let aura = cast_named(&mut game, "See Red", Some(Target::Card(host)));
        settle(&mut game);
        assert_eq!(stats(&game, host), (4, 3));
        assert!(game.keywords(host).contains(Keywords::FIRST_STRIKE));
        if attacked {
            let lands = ["Mountain", "Forest", "Forest"]
                .map(|name| put(&mut game, P, name, Zone::Battlefield));
            attack(&mut game, host);
            game.begin_step(Step::Main2);
            game.give_priority();
            for card in lands {
                act(&mut game, Action::TapMana { card });
            }
        }
        let corsair = cast_named(&mut game, "Swaggering Corsair", None);
        settle(&mut game);
        assert_eq!(
            game.object_view(corsair).counters.get(CounterKind::PlusOne),
            u64::from(attacked)
        );
        game.begin_step(Step::End);
        game.give_priority();
        game.prepare_triggers();
        settle(&mut game);
        assert_eq!(
            game.object_view(aura).zone,
            if attacked {
                Zone::Battlefield
            } else {
                Zone::Graveyard
            }
        );
    }
}

#[test]
fn shake_the_foundations_spares_flyers_and_draws_while_ferocidons_enrage() {
    let mut game = scenario(P);
    let dinosaur = put(&mut game, P, "Silverclad Ferocidons", Zone::Battlefield);
    let flyer = put(&mut game, Q, "Vampire Revenant", Zone::Battlefield);
    let land = put(&mut game, Q, "Forest", Zone::Battlefield);
    cast_named(&mut game, "Shake the Foundations", None);
    pass_pair(&mut game);
    assert_eq!(game.object_view(dinosaur).damage, 1);
    assert_eq!(game.object_view(flyer).damage, 0);
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 1);
    pass_pair(&mut game);
    assert_eq!(game.actor(), Some(Q));
    let sacrifice = game.object_ref(land);
    act(&mut game, Action::Sacrifice { object: sacrifice });
    settle(&mut game);
    assert_eq!(game.object_view(land).zone, Zone::Graveyard);
    assert_eq!(game.object_view(flyer).zone, Zone::Battlefield);
}

#[test]
fn shatter_destroys_an_artifact_even_if_it_is_yours() {
    let mut game = scenario(P);
    let own_artifact = put(&mut game, P, "Colossus Hammer", Zone::Battlefield);
    let enemy_artifact = put(&mut game, Q, "Colossus Hammer", Zone::Battlefield);
    cast_named(&mut game, "Shatter", Some(Target::Card(own_artifact)));
    settle(&mut game);
    assert_eq!(game.object_view(own_artifact).zone, Zone::Graveyard);
    assert_eq!(game.object_view(enemy_artifact).zone, Zone::Battlefield);
}

#[test]
fn rix_raptors_and_dinosaurs_have_their_printed_bodies() {
    let mut game = scenario(P);
    let horncrest = cast_named(&mut game, "Stampeding Horncrest", None);
    settle(&mut game);
    assert_eq!(stats(&game, horncrest), (4, 4));
    assert!(!game.keywords(horncrest).contains(Keywords::HASTE));
    let raptor = cast_named(&mut game, "Orazca Raptor", None);
    settle(&mut game);
    assert_eq!(stats(&game, raptor), (3, 4));
    assert!(game.keywords(horncrest).contains(Keywords::HASTE));
    game.move_object(raptor, Zone::Graveyard);
    assert!(!game.keywords(horncrest).contains(Keywords::HASTE));
    let firebreather = cast_named(&mut game, "Sun-Collared Raptor", None);
    settle(&mut game);
    assert!(game.keywords(firebreather).contains(Keywords::TRAMPLE));
    for expected in [4, 7] {
        act(
            &mut game,
            Action::AnnounceActivate {
                card: firebreather,
                ability: 0,
                counter_payment: Counters::default(),
            },
        );
        pay(&mut game);
        settle(&mut game);
        assert_eq!(stats(&game, firebreather), (expected, 2));
    }
}

#[test]
fn storm_fleet_swashbuckler_gains_double_strike_only_after_ascend() {
    let mut game = scenario(P);
    for _ in 0..8 {
        put(&mut game, P, "Forest", Zone::Battlefield);
    }
    let pirate = cast_named(&mut game, "Storm Fleet Swashbuckler", None);
    settle(&mut game);
    assert!(!game.keywords(pirate).contains(Keywords::DOUBLE_STRIKE));
    let land = put(&mut game, P, "Forest", Zone::Hand);
    act(&mut game, Action::PlayLand { card: land });
    assert!(game.keywords(pirate).contains(Keywords::DOUBLE_STRIKE));
    game.move_object(land, Zone::Exile);
    assert!(game.keywords(pirate).contains(Keywords::DOUBLE_STRIKE));
}

#[test]
fn voracious_vampire_can_target_its_own_controlled_incarnation() {
    let mut game = scenario(P);
    let enemy = put(&mut game, Q, "Vampire Champion", Zone::Battlefield);
    let source = cast_named(&mut game, "Voracious Vampire", None);
    pass_pair(&mut game);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(enemy),
        },
    );
    select_target(&mut game, Target::Card(source));
    settle(&mut game);
    assert_eq!(stats(&game, source), (3, 3));
    assert!(game.keywords(source).contains(Keywords::MENACE));
}
