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

const ENERGY: PlayerCounterKind = PlayerCounterKind::Energy;

fn energy(game: &Game) -> u64 {
    game.state.players[P.index()].player_counter(ENERGY)
}

fn gain_energy(game: &mut Game, amount: u64) {
    game.state.players[P.index()].add_player_counter(ENERGY, amount);
}

fn announce_activation(game: &mut Game, card: CardId, ability: u16) {
    act(
        game,
        Action::AnnounceActivate {
            card,
            ability,
            counter_payment: Counters::default(),
        },
    );
}

fn activate_without_targets(game: &mut Game, card: CardId) {
    choose(game, |action| {
        matches!(
            *action,
            Action::Activate { card: source, ability: 0, .. }
                | Action::AnnounceActivate { card: source, ability: 0, .. } if source == card
        )
    });
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
}

fn next_main(game: &mut Game, player: Player) {
    let turn = game.state.turn;
    reach(game, |game| {
        game.state.turn > turn && game.state.active == player && game.state.step == Step::Main1
    });
}

#[test]
fn aether_chaser_and_poisoner_can_spend_their_entry_energy_on_attacks() {
    for (name, keyword) in [
        ("Aether Chaser", Keywords::FIRST_STRIKE),
        ("Aether Poisoner", Keywords::DEATHTOUCH),
    ] {
        let mut game = scenario(P);
        let source = put(&mut game, P, name, Zone::Hand);
        cast(&mut game, source, None);
        settle(&mut game);
        assert_eq!(energy(&game), 2);
        assert!(game.keywords(source).contains(keyword));
        next_main(&mut game, P);
        assert_eq!(energy(&game), 2);
        start_attack(&mut game, &[source]);
        pass_pair(&mut game);
        let mut decline = game.clone();
        act(&mut decline, Action::ChooseOptional { accept: false });
        assert_eq!(energy(&decline), 2);
        assert!(decline.controlled_token_ids(P).next().is_none());
        act(&mut game, Action::ChooseOptional { accept: true });
        assert_eq!(energy(&game), 0);
        let servo = game.controlled_token_ids(P).next().unwrap();
        assert_eq!(game.object_view(servo).card, Card::from_catalogue_id(5487));
        assert!(!game.object_view(servo).tapped);
        assert!(game.state.attackers.iter().all(|row| row.card != servo));
    }
}

#[test]
fn scrapper_champion_spends_energy_even_if_counters_cannot_be_placed() {
    let mut game = scenario(P);
    let champion = put(&mut game, P, "Scrapper Champion", Zone::Hand);
    cast(&mut game, champion, None);
    settle(&mut game);
    assert_eq!(energy(&game), 2);
    assert!(game.keywords(champion).contains(Keywords::DOUBLE_STRIKE));
    next_main(&mut game, P);
    start_attack(&mut game, &[champion]);
    pass_pair(&mut game);

    let mut prohibited = game.clone();
    put(&mut prohibited, Q, "Solemnity", Zone::Battlefield);
    act(&mut prohibited, Action::ChooseOptional { accept: true });
    assert_eq!(energy(&prohibited), 0);
    assert_eq!(prohibited.counter_count(champion, CounterKind::PlusOne), 0);

    act(&mut game, Action::ChooseOptional { accept: true });
    assert_eq!(energy(&game), 0);
    assert_eq!(game.counter_count(champion, CounterKind::PlusOne), 1);
    reach(&mut game, |game| game.state.step == Step::EndCombat);
    assert_eq!(game.state.players[Q.index()].life, 14);
}

#[test]
fn glint_sleeve_siphoner_gains_on_entry_and_attack_and_spends_on_own_upkeep() {
    let mut game = scenario(P);
    let source = put(&mut game, P, "Glint-Sleeve Siphoner", Zone::Hand);
    cast(&mut game, source, None);
    settle(&mut game);
    assert_eq!(energy(&game), 1);
    assert!(game.keywords(source).contains(Keywords::MENACE));
    next_main(&mut game, P);
    assert_eq!(energy(&game), 1);
    assert_eq!(game.state.players[P.index()].life, 20);
    start_attack(&mut game, &[source]);
    pass_pair(&mut game);
    assert_eq!(energy(&game), 2);
    let turn = game.state.turn;
    reach(&mut game, |game| {
        game.state.turn > turn
            && game.state.active == P
            && game.state.step == Step::Upkeep
            && !game.state.stack.is_empty()
    });
    pass_pair(&mut game);
    let mut decline = game.clone();
    act(&mut decline, Action::ChooseOptional { accept: false });
    assert_eq!(energy(&decline), 2);
    assert_eq!(decline.state.players[P.index()].life, 20);
    let before = game.state.players[P.index()].library.len();
    act(&mut game, Action::ChooseOptional { accept: true });
    assert_eq!(game.state.players[P.index()].life, 19);
    assert_eq!(game.state.players[P.index()].library.len(), before - 1);
    assert_eq!(energy(&game), 0);
}

#[test]
fn gontis_machinations_counts_only_the_first_loss_then_pays_energy_and_source() {
    let mut game = scenario(P);
    let source = put(&mut game, P, "Gonti's Machinations", Zone::Hand);
    let shocks = [(), ()].map(|_| put(&mut game, P, "Shock", Zone::Hand));
    let opposing = put(&mut game, Q, "Shock", Zone::Hand);
    let mountain = put(&mut game, Q, "Mountain", Zone::Battlefield);
    cast(&mut game, source, None);
    settle(&mut game);
    for spell in shocks {
        cast(&mut game, spell, Some(Target::Player(P)));
        settle(&mut game);
        assert_eq!(energy(&game), 1);
    }
    reject(
        &mut game,
        Action::AnnounceActivate {
            card: source,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    next_main(&mut game, Q);
    act(&mut game, Action::TapMana { card: mountain });
    cast(&mut game, opposing, Some(Target::Player(P)));
    settle(&mut game);
    assert_eq!(energy(&game), 2);
    assert_eq!(game.state.players[P.index()].life, 14);
    if game.actor() == Some(Q) {
        act(&mut game, Action::Pass);
    }
    activate_without_targets(&mut game, source);
    assert_eq!(energy(&game), 0);
    assert_eq!(game.object_view(source).zone, Zone::Graveyard);
    assert_eq!(game.state.players[Q.index()].life, 20);
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].life, 17);
    assert_eq!(game.state.players[Q.index()].life, 17);
}

#[test]
fn lightning_runner_spends_the_settled_energy_and_repeats_in_extra_combat() {
    let mut game = scenario(P);
    let runner = put(&mut game, P, "Lightning Runner", Zone::Hand);
    let helper = put(&mut game, P, "Llanowar Elves", Zone::Battlefield);
    cast(&mut game, runner, None);
    settle(&mut game);
    assert!(
        game.keywords(runner)
            .contains(Keywords::HASTE.union(Keywords::DOUBLE_STRIKE))
    );

    let mut short = game.clone();
    gain_energy(&mut short, 5);
    start_attack(&mut short, &[runner]);
    pass_pair(&mut short);
    assert_eq!(energy(&short), 7);
    assert_eq!(short.state.pending, Pending::Priority);

    gain_energy(&mut game, 6);
    start_attack(&mut game, &[runner, helper]);
    pass_pair(&mut game);
    assert_eq!(energy(&game), 8);
    act(&mut game, Action::ChooseOptional { accept: true });
    assert_eq!(energy(&game), 0);
    assert!(!game.object_view(helper).tapped && !game.object_view(runner).tapped);
    let turn = game.state.turn;
    start_attack(&mut game, &[runner]);
    assert_eq!(game.state.turn, turn);
    assert_eq!(game.state.players[Q.index()].life, 15);
    pass_pair(&mut game);
    assert_eq!(energy(&game), 2);
}

fn improvise(game: &mut Game, artifacts: &[CardId]) {
    act(game, Action::BeginImprovise);
    for &card in artifacts {
        let object = game.object_ref(card);
        act(game, Action::ChooseImproviser { object });
    }
}

#[test]
fn battle_at_the_bridge_improvises_only_generic_x_and_gains_that_much_life() {
    let mut game = scenario(P);
    let spell = put(&mut game, P, "Battle at the Bridge", Zone::Hand);
    let target_card = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    let artifacts = [(); 3].map(|_| put(&mut game, P, "Short Bow", Zone::Battlefield));
    game.state.players[P.index()].mana = [0; 6];
    reject(&mut game, Action::AnnounceCast { card: spell });
    game.state.players[P.index()].mana = [0, 0, 1, 0, 0, 0];
    act(&mut game, Action::AnnounceCast { card: spell });
    act(&mut game, Action::ChooseX { value: 3 });
    act(&mut game, target(target_card));
    improvise(&mut game, &artifacts);
    act(
        &mut game,
        Action::PayCosts {
            payment: [0, 0, 1, 0, 0, 0],
        },
    );
    settle(&mut game);
    assert_eq!(game.object_view(target_card).zone, Zone::Graveyard);
    assert_eq!(game.state.players[P.index()].life, 23);
    assert!(
        artifacts
            .into_iter()
            .all(|card| game.object_view(card).tapped)
    );
}

fn cast_improvised_creature(game: &mut Game, name: &str) -> CardId {
    let helper = put(game, P, "Ornithopter", Zone::Hand);
    cast(game, helper, None);
    settle(game);
    let source = put(game, P, name, Zone::Hand);
    let (mut payment, generic) = Card::from_name(name).unwrap().cost();
    payment[5] = generic - 1;
    game.state.players[P.index()].mana = payment;
    act(game, Action::AnnounceCast { card: source });
    improvise(game, &[helper]);
    act(game, Action::PayCosts { payment });
    settle(game);
    assert!(game.object_view(helper).tapped && game.on_battlefield(source));
    source
}

#[test]
fn enraged_giant_and_freejam_regent_improvise_but_keep_their_colored_costs() {
    let mut red = scenario(P);
    let giant = cast_improvised_creature(&mut red, "Enraged Giant");
    assert!(
        red.keywords(giant)
            .contains(Keywords::TRAMPLE.union(Keywords::HASTE))
    );
    start_attack(&mut red, &[giant]);

    let mut flying = scenario(P);
    let regent = cast_improvised_creature(&mut flying, "Freejam Regent");
    assert!(flying.keywords(regent).contains(Keywords::FLYING));
    put(&mut flying, P, "Short Bow", Zone::Battlefield);
    flying.state.players[P.index()].mana = [0, 0, 0, 1, 0, 0];
    reject(
        &mut flying,
        Action::AnnounceActivate {
            card: regent,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    flying.state.players[P.index()].mana = [0, 0, 0, 2, 0, 2];
    for power in [6, 8] {
        activate_without_targets(&mut flying, regent);
        settle(&mut flying);
        assert_eq!(stats(&flying, regent), (power, 4));
    }
    flying.finish_cleanup();
    assert_eq!(stats(&flying, regent), (4, 4));
}

#[test]
fn herald_of_anguish_spends_artifact_as_a_cost_and_demands_end_step_discard() {
    let mut game = scenario(P);
    let herald = cast_improvised_creature(&mut game, "Herald of Anguish");
    let enemy = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    let artifact = put(&mut game, P, "Short Bow", Zone::Battlefield);
    let drop = put(&mut game, Q, "Island", Zone::Hand);
    assert!(game.keywords(herald).contains(Keywords::FLYING));

    game.state.players[P.index()].mana = [0, 0, 1, 0, 0, 1];
    announce_activation(&mut game, herald, 0);
    act(&mut game, target(enemy));
    let object = game.object_ref(artifact);
    act(&mut game, Action::ChooseAdditionalCost { object });
    pay(&mut game);
    assert_eq!(game.object_view(artifact).zone, Zone::Graveyard);
    assert!(game.on_battlefield(enemy));
    settle(&mut game);
    assert_eq!(game.object_view(enemy).zone, Zone::Graveyard);
    assert_eq!(game.object_view(drop).zone, Zone::Hand);
    reach(&mut game, |game| {
        game.state.step == Step::End && !game.state.stack.is_empty()
    });
    pass_pair(&mut game);
    assert_eq!(game.actor(), Some(Q));
    act(&mut game, Action::Discard { card: drop });
    assert_eq!(game.object_view(drop).zone, Zone::Graveyard);
}
