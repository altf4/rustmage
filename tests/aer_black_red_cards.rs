//! Native gameplay for the Aether Revolt black and red definitions.
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn target(card: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(card),
    }
}

fn sacrifice(game: &Game, card: CardId) -> Action {
    Action::Sacrifice {
        object: game.object_ref(card),
    }
}

fn reach(game: &mut Game, goal: impl Fn(&Game) -> bool) {
    for _ in 0..80 {
        if goal(game) {
            return;
        }
        choose(game, |action| {
            matches!(
                action,
                Action::Pass
                    | Action::FinishAttackers
                    | Action::FinishBlockers
                    | Action::PutTrigger { .. }
            )
        });
    }
    panic!("gameplay goal not reached: {:?}", game.state.pending);
}

fn start_attack(game: &mut Game, cards: &[CardId]) {
    reach(game, |game| game.state.pending == Pending::Attackers);
    for &card in cards {
        act(game, Action::Attack { card });
    }
    act(game, Action::FinishAttackers);
}

#[test]
fn gifted_aetherborn_deathtouch_and_lifelink_use_actual_combat_damage() {
    let mut game = scenario(P);
    let aetherborn = put(&mut game, P, "Gifted Aetherborn", Zone::Battlefield);
    let blocker = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    start_attack(&mut game, &[aetherborn]);
    reach(&mut game, |game| {
        game.state.step == Step::Blockers
            && game.legal_actions().contains(&Action::Block {
                blocker,
                attacker: aetherborn,
            })
    });
    act(
        &mut game,
        Action::Block {
            blocker,
            attacker: aetherborn,
        },
    );
    act(&mut game, Action::FinishBlockers);
    reach(&mut game, |game| {
        game.object_view(blocker).zone == Zone::Graveyard
    });
    assert_eq!(game.object_view(aetherborn).zone, Zone::Graveyard);
    assert_eq!(game.state.players[P.index()].life, 22);
    assert_eq!(game.state.players[Q.index()].life, 20);
}

#[test]
fn fatal_push_checks_revolt_and_live_mana_value_on_resolution() {
    let mut game = scenario(P);
    let push = put(&mut game, P, "Fatal Push", Zone::Hand);
    let answer = put(&mut game, P, "Unsummon", Zone::Hand);
    let small = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    let four = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    let five = put(&mut game, Q, "Serra Angel", Zone::Battlefield);
    let own = put(&mut game, P, "Llanowar Elves", Zone::Battlefield);

    let mut ordinary = game.clone();
    cast(&mut ordinary, push, Some(Target::Card(small)));
    settle(&mut ordinary);
    assert_eq!(ordinary.object_view(small).zone, Zone::Graveyard);

    let mut too_big = game.clone();
    cast(&mut too_big, push, Some(Target::Card(five)));
    cast(&mut too_big, answer, Some(Target::Card(own)));
    settle(&mut too_big);
    assert!(too_big.on_battlefield(five));

    cast(&mut game, push, Some(Target::Card(four)));
    let mut no_revolt = game.clone();
    settle(&mut no_revolt);
    assert!(no_revolt.on_battlefield(four));
    cast(&mut game, answer, Some(Target::Card(own)));
    settle(&mut game);
    assert_eq!(game.object_view(own).zone, Zone::Hand);
    assert_eq!(game.object_view(four).zone, Zone::Graveyard);
}

#[test]
fn chandras_revolution_resolves_each_surviving_target_group() {
    let mut game = scenario(P);
    let source = put(&mut game, P, "Chandra's Revolution", Zone::Hand);
    let answer = put(&mut game, P, "Unsummon", Zone::Hand);
    let creature = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    let land = put(&mut game, Q, "Island", Zone::Battlefield);
    announce(
        &mut game,
        source,
        &[Target::Card(creature), Target::Card(land)],
    );

    let mut both = game.clone();
    settle(&mut both);
    assert_eq!(both.object_view(creature).zone, Zone::Graveyard);
    assert!(both.object_view(land).tapped);

    cast(&mut game, answer, Some(Target::Card(creature)));
    settle(&mut game);
    assert_eq!(game.object_view(creature).zone, Zone::Hand);
    assert!(game.object_view(land).tapped);
    let first = game.state.turn + 1;
    reach(&mut game, |game| {
        game.state.turn == first && game.state.step == Step::Main1
    });
    assert!(game.object_view(land).tapped);
    reach(&mut game, |game| {
        game.state.turn == first + 2 && game.state.step == Step::Main1
    });
    assert!(!game.object_view(land).tapped);
}

#[test]
fn foundry_hornet_rechecks_counters_and_shrinks_the_opposing_cohort() {
    let mut game = scenario(P);
    let hornet = put(&mut game, P, "Foundry Hornet", Zone::Hand);
    let friend = put(&mut game, P, "Llanowar Elves", Zone::Battlefield);
    let enemy = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    let bounce = put(&mut game, P, "Unsummon", Zone::Hand);

    let mut no_trigger = game.clone();
    cast(&mut no_trigger, hornet, None);
    pass_pair(&mut no_trigger);
    assert!(no_trigger.state.stack.is_empty());
    assert_eq!(stats(&no_trigger, enemy), (3, 3));

    game.add_counter(friend, CounterKind::PlusOne, 1);
    cast(&mut game, hornet, None);
    pass_pair(&mut game);
    assert_eq!(game.state.stack.len(), 1);
    let mut remove_countered_creature = game.clone();
    cast(
        &mut remove_countered_creature,
        bounce,
        Some(Target::Card(friend)),
    );
    settle(&mut remove_countered_creature);
    assert_eq!(stats(&remove_countered_creature, enemy), (3, 3));

    settle(&mut game);
    assert_eq!(stats(&game, enemy), (2, 2));
    assert_eq!(stats(&game, friend), (2, 2));
    assert!(game.keywords(hornet).contains(Keywords::FLYING));
    game.finish_cleanup();
    assert_eq!(stats(&game, enemy), (3, 3));
}

#[test]
fn invigorated_rampage_keeps_the_modes_and_required_targets_distinct() {
    let mut game = scenario(P);
    let spell = put(&mut game, P, "Invigorated Rampage", Zone::Hand);
    let first = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let second = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    let bounce = put(&mut game, P, "Unsummon", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: spell });
    let mut single = game.clone();
    act(&mut single, Action::ChooseMode { mode: 0 });
    act(&mut single, target(first));
    pay(&mut single);
    settle(&mut single);
    assert_eq!(stats(&single, first), (6, 2));
    assert!(single.keywords(first).contains(Keywords::TRAMPLE));
    assert_eq!(stats(&single, second), (3, 3));

    act(&mut game, Action::ChooseMode { mode: 1 });
    act(&mut game, target(first));
    reject(&mut game, target(first));
    act(&mut game, target(second));
    pay(&mut game);
    let mut both = game.clone();
    settle(&mut both);
    assert_eq!(stats(&both, first), (4, 2));
    assert_eq!(stats(&both, second), (5, 3));
    assert!(both.keywords(second).contains(Keywords::TRAMPLE));
    cast(&mut game, bounce, Some(Target::Card(second)));
    settle(&mut game);
    assert_eq!(stats(&game, first), (4, 2));
    assert!(game.keywords(first).contains(Keywords::TRAMPLE));
    game.finish_cleanup();
    assert_eq!(stats(&game, first), (2, 2));
    assert!(!game.keywords(first).contains(Keywords::TRAMPLE));
}

#[test]
fn ironclad_revolutionary_artifact_payment_survives_counter_prohibition() {
    let mut game = scenario(P);
    let spell = put(&mut game, P, "Ironclad Revolutionary", Zone::Hand);
    let artifact = put(&mut game, P, "Mind Stone", Zone::Battlefield);
    let enemy = put(&mut game, Q, "Short Bow", Zone::Battlefield);
    cast(&mut game, spell, None);
    pass_pair(&mut game);
    pass_pair(&mut game);
    let foreign = sacrifice(&game, enemy);
    reject(&mut game, foreign);
    let mut decline = game.clone();
    act(&mut decline, Action::DeclineEffectPayment);
    assert!(decline.on_battlefield(artifact));
    assert_eq!(decline.state.players[Q.index()].life, 20);
    let mut no_counters = game.clone();
    put(&mut no_counters, Q, "Solemnity", Zone::Battlefield);

    let payment = sacrifice(&game, artifact);
    act(&mut game, payment.clone());
    settle(&mut game);
    assert_eq!(game.object_view(artifact).zone, Zone::Graveyard);
    assert_eq!(game.counter_count(spell, CounterKind::PlusOne), 2);
    assert_eq!(game.state.players[Q.index()].life, 18);
    act(&mut no_counters, payment);
    settle(&mut no_counters);
    assert_eq!(no_counters.counter_count(spell, CounterKind::PlusOne), 0);
    assert_eq!(no_counters.state.players[Q.index()].life, 18);
}

#[test]
fn vengeful_rebel_targets_only_an_opposing_creature_after_revolt() {
    let mut game = scenario(P);
    let rebel = put(&mut game, P, "Vengeful Rebel", Zone::Hand);
    let friend = put(&mut game, P, "Llanowar Elves", Zone::Battlefield);
    let leave = put(&mut game, P, "Gingerbrute", Zone::Battlefield);
    let enemy = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    let bounce = put(&mut game, P, "Unsummon", Zone::Hand);
    let mut no_revolt = game.clone();
    cast(&mut no_revolt, rebel, None);
    pass_pair(&mut no_revolt);
    assert_eq!(no_revolt.state.pending, Pending::Priority);
    assert!(no_revolt.state.stack.is_empty());

    cast(&mut game, bounce, Some(Target::Card(leave)));
    settle(&mut game);
    cast(&mut game, rebel, None);
    pass_pair(&mut game);
    reject(&mut game, target(friend));
    act(&mut game, target(enemy));
    settle(&mut game);
    assert_eq!(game.object_view(enemy).zone, Zone::Graveyard);
    assert!(game.on_battlefield(friend));
}

#[test]
fn weldfast_engineer_targets_an_artifact_creature_at_own_combat() {
    let mut game = scenario(P);
    let engineer = put(&mut game, P, "Weldfast Engineer", Zone::Battlefield);
    let valid = put(&mut game, P, "Gingerbrute", Zone::Battlefield);
    let foreign = put(&mut game, Q, "Gingerbrute", Zone::Battlefield);
    let vehicle = put(&mut game, P, "Cultivator's Caravan", Zone::Battlefield);
    pass_pair(&mut game);
    for invalid in [engineer, foreign, vehicle] {
        reject(&mut game, target(invalid));
    }
    act(&mut game, target(valid));
    settle(&mut game);
    assert_eq!(stats(&game, valid), (3, 1));
    assert_eq!(stats(&game, foreign), (1, 1));
    game.finish_cleanup();
    assert_eq!(stats(&game, valid), (1, 1));
}
