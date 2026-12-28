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

fn alternate_activation_cost(game: &mut Game, card: CardId) {
    let object = game.object_ref(card);
    act(game, Action::ChooseAdditionalCost { object });
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
}

fn sweep_artifacts(game: &mut Game, spell: CardId) {
    act(game, Action::AnnounceCast { card: spell });
    act(game, Action::ChooseMode { mode: 1 });
    pay(game);
    pass_pair(game);
}

fn cast_with_x(game: &mut Game, spell: CardId, targets: &[CardId]) {
    act(game, Action::AnnounceCast { card: spell });
    act(
        game,
        Action::ChooseX {
            value: targets.len() as u32,
        },
    );
    for &card in targets {
        act(game, target(card));
    }
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
    pay(game);
}

#[test]
fn gremlin_infestation_tracks_the_artifacts_controller_and_its_departure() {
    let mut game = scenario(P);
    let aura = put(&mut game, P, "Gremlin Infestation", Zone::Hand);
    let host = put(&mut game, P, "Mind Stone", Zone::Battlefield);
    let other = put(&mut game, Q, "Short Bow", Zone::Battlefield);
    let exchange = put(&mut game, P, "Role Reversal", Zone::Hand);
    let sweep = put(&mut game, P, "Cleansing Nova", Zone::Hand);
    cast(&mut game, aura, Some(Target::Card(host)));
    settle(&mut game);
    announce(
        &mut game,
        exchange,
        &[Target::Card(host), Target::Card(other)],
    );
    settle(&mut game);
    assert_eq!(game.object_view(host).controller, Q);

    let mut departure = game.clone();
    sweep_artifacts(&mut departure, sweep);
    settle(&mut departure);
    assert_eq!(departure.object_view(aura).zone, Zone::Graveyard);
    assert_eq!(departure.object_view(host).zone, Zone::Graveyard);
    let tokens: Vec<_> = departure.controlled_token_ids(P).collect();
    assert_eq!(tokens.len(), 1);
    assert_eq!(
        departure.object_view(tokens[0]).card,
        Card::from_catalogue_id(17718)
    );

    reach(&mut game, |game| {
        game.state.step == Step::End && !game.state.stack.is_empty()
    });
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].life, 20);
    assert_eq!(game.state.players[Q.index()].life, 18);
}

#[test]
fn midnight_entourage_buffs_other_allies_and_observes_simultaneous_deaths() {
    let mut game = scenario(P);
    let lord = put(&mut game, P, "Midnight Entourage", Zone::Battlefield);
    let allied = put(&mut game, P, "Gifted Aetherborn", Zone::Battlefield);
    let opposing = put(&mut game, Q, "Gifted Aetherborn", Zone::Battlefield);
    let judgment = put(&mut game, P, "Day of Judgment", Zone::Hand);
    assert_eq!(stats(&game, lord), (3, 3));
    assert_eq!(stats(&game, allied), (3, 4));
    assert_eq!(stats(&game, opposing), (2, 3));
    cast(&mut game, judgment, None);
    reach(&mut game, |game| {
        game.state.pending == Pending::Priority && game.state.stack.is_empty()
    });
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 2);
    assert_eq!(game.state.players[P.index()].life, 18);
}

#[test]
fn ravenous_intruder_pays_each_artifact_before_getting_a_temporary_bonus() {
    let mut game = scenario(P);
    let source = put(&mut game, P, "Ravenous Intruder", Zone::Battlefield);
    let materials =
        ["Short Bow", "Gingerbrute"].map(|name| put(&mut game, P, name, Zone::Battlefield));
    let foreign = put(&mut game, Q, "Short Bow", Zone::Battlefield);
    let own_plain = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    game.state.players[P.index()].mana = [0; 6];
    for (index, card) in materials.into_iter().enumerate() {
        announce_activation(&mut game, source, 0);
        for invalid in [foreign, own_plain] {
            let object = game.object_ref(invalid);
            reject(&mut game, Action::ChooseAdditionalCost { object });
        }
        alternate_activation_cost(&mut game, card);
        assert_eq!(game.object_view(card).zone, Zone::Graveyard);
        assert_eq!(
            stats(&game, source),
            (1 + index as i128 * 2, 2 + index as i128 * 2)
        );
        settle(&mut game);
    }
    assert_eq!(stats(&game, source), (5, 6));
    game.finish_cleanup();
    assert_eq!(stats(&game, source), (1, 2));
}

#[test]
fn reckless_racer_offers_a_real_discard_on_tap_and_draws_only_if_paid() {
    let mut game = scenario(P);
    let racer = put(&mut game, P, "Reckless Racer", Zone::Battlefield);
    assert!(game.keywords(racer).contains(Keywords::FIRST_STRIKE));
    let mut empty = game.clone();
    start_attack(&mut empty, &[racer]);
    pass_pair(&mut empty);
    assert_eq!(empty.state.pending, Pending::Priority);
    assert!(empty.observe(P).effect_choice.is_none());

    let discard = put(&mut game, P, "Plains", Zone::Hand);
    let top = put(&mut game, P, "Opt", Zone::Library);
    start_attack(&mut game, &[racer]);
    pass_pair(&mut game);
    assert!(game.observe(Q).effect_choice.is_none());
    let mut decline = game.clone();
    act(&mut decline, Action::DeclineEffectPayment);
    assert_eq!(decline.object_view(discard).zone, Zone::Hand);
    assert_eq!(decline.object_view(top).zone, Zone::Library);
    act(&mut game, Action::Discard { card: discard });
    assert_eq!(game.object_view(discard).zone, Zone::Graveyard);
    assert_eq!(game.object_view(top).zone, Zone::Hand);
}

#[test]
fn release_the_gremlins_creates_x_even_when_a_target_survives() {
    let mut game = scenario(P);
    let spell = put(&mut game, P, "Release the Gremlins", Zone::Hand);
    let ordinary = put(&mut game, Q, "Mind Stone", Zone::Battlefield);
    let indestructible = put(&mut game, Q, "Darksteel Ingot", Zone::Battlefield);
    let mut zero = game.clone();
    cast_with_x(&mut zero, spell, &[]);
    settle(&mut zero);
    assert_eq!(zero.controlled_token_ids(P).count(), 0);

    cast_with_x(&mut game, spell, &[ordinary, indestructible]);
    settle(&mut game);
    assert_eq!(game.object_view(ordinary).zone, Zone::Graveyard);
    assert!(game.on_battlefield(indestructible));
    let tokens: Vec<_> = game.controlled_token_ids(P).collect();
    assert_eq!(tokens.len(), 2);
    for token in tokens {
        assert_eq!(game.object_view(token).card, Card::from_catalogue_id(17718));
        assert_eq!(stats(&game, token), (2, 2));
    }
}

#[test]
fn siege_modification_animates_a_vehicle_and_ends_when_vehicle_type_is_lost() {
    let mut game = scenario(P);
    let source = put(&mut game, P, "Siege Modification", Zone::Hand);
    let vehicle = put(&mut game, P, "Cultivator's Caravan", Zone::Battlefield);
    let other = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let containment = put(&mut game, P, "Minimus Containment", Zone::Hand);
    let mut creature = game.clone();
    cast(&mut creature, source, Some(Target::Card(other)));
    settle(&mut creature);
    assert_eq!(stats(&creature, other), (5, 2));
    assert!(creature.keywords(other).contains(Keywords::FIRST_STRIKE));
    assert!(!creature.has_subtype(other, "Vehicle"));

    assert!(!game.is_creature(vehicle));
    cast(&mut game, source, Some(Target::Card(vehicle)));
    settle(&mut game);
    assert!(game.is_creature(vehicle));
    assert_eq!(stats(&game, vehicle), (8, 5));
    assert!(game.keywords(vehicle).contains(Keywords::FIRST_STRIKE));
    cast(&mut game, containment, Some(Target::Card(vehicle)));
    settle(&mut game);
    assert!(!game.has_subtype(vehicle, "Vehicle"));
    assert!(!game.is_creature(vehicle));
    assert_eq!(game.object_view(source).zone, Zone::Graveyard);
}

#[test]
fn sly_requisitioner_counts_controlled_artifact_cards_actually_entering_graveyards() {
    let mut game = scenario(P);
    let source = cast_improvised_creature(&mut game, "Sly Requisitioner");
    let own = put(&mut game, P, "Gingerbrute", Zone::Battlefield);
    let borrowed = put(&mut game, Q, "Gingerbrute", Zone::Battlefield);
    let token = spawn(
        &mut game,
        P,
        Card::from_catalogue_id(5487),
        Zone::Battlefield,
    );
    let original_servo = game.object_ref(token);
    let swap = put(&mut game, P, "Switcheroo", Zone::Hand);
    let sweep = put(&mut game, P, "Cleansing Nova", Zone::Hand);
    game.state.players[P.index()].mana = [8; 6];
    announce(
        &mut game,
        swap,
        &[Target::Card(own), Target::Card(borrowed)],
    );
    settle(&mut game);
    // Ornithopter used to improvise is another nontoken controlled artifact.
    let mut redirected = game.clone();
    put(&mut redirected, Q, "Rest in Peace", Zone::Battlefield);
    sweep_artifacts(&mut redirected, sweep);
    settle(&mut redirected);
    assert_eq!(redirected.controlled_token_ids(P).count(), 0);
    assert_eq!(redirected.object_view(borrowed).zone, Zone::Exile);

    sweep_artifacts(&mut game, sweep);
    reach(&mut game, |game| {
        game.state.pending == Pending::Priority && game.state.stack.is_empty()
    });
    assert_eq!(game.object_view(borrowed).zone, Zone::Graveyard);
    assert_eq!(game.object_view(own).zone, Zone::Graveyard);
    assert!(game.on_battlefield(source));
    let tokens: Vec<_> = game.controlled_token_ids(P).collect();
    assert_eq!(tokens.len(), 2);
    for id in tokens {
        assert_ne!(game.object_ref(id), original_servo);
        assert_eq!(game.object_view(id).card, Card::from_catalogue_id(5487));
    }
}

#[test]
fn yahenni_grows_from_opposing_deaths_and_sacrifices_another_creature_to_survive() {
    let mut game = scenario(P);
    let source = put(&mut game, P, "Yahenni, Undying Partisan", Zone::Battlefield);
    let other = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let enemy = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    let judgment = put(&mut game, P, "Day of Judgment", Zone::Hand);
    assert!(game.keywords(source).contains(Keywords::HASTE));
    cast(&mut game, judgment, None);
    announce_activation(&mut game, source, 0);
    for card in [source, enemy] {
        let object = game.object_ref(card);
        reject(&mut game, Action::ChooseAdditionalCost { object });
    }
    alternate_activation_cost(&mut game, other);
    assert_eq!(game.object_view(other).zone, Zone::Graveyard);
    pass_pair(&mut game);
    assert!(game.keywords(source).contains(Keywords::INDESTRUCTIBLE));
    settle(&mut game);
    assert!(game.on_battlefield(source));
    assert_eq!(game.object_view(enemy).zone, Zone::Graveyard);
    assert_eq!(game.counter_count(source, CounterKind::PlusOne), 1);
    game.finish_cleanup();
    assert!(!game.keywords(source).contains(Keywords::INDESTRUCTIBLE));
}

fn free_cast(game: &Game, card: CardId) -> Action {
    Action::CastFreeDuringResolution {
        object: game.object_ref(card),
        face: CastFace::Normal,
    }
}

fn finish_free_cast(game: &mut Game) {
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
    if game
        .legal_actions()
        .contains(&Action::FinishResolutionCasts)
    {
        act(game, Action::FinishResolutionCasts);
    }
}

#[test]
fn indomitable_creativity_counts_actual_destructions_and_batches_entries() {
    let mut game = scenario(P);
    let spell = put(&mut game, P, "Indomitable Creativity", Zone::Hand);
    let one = put(&mut game, P, "Short Bow", Zone::Battlefield);
    let two = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    let protected = put(&mut game, Q, "Darksteel Ingot", Zone::Battlefield);
    put(&mut game, P, "Rest in Peace", Zone::Battlefield);
    let own_entry = put(&mut game, P, "Essence Warden", Zone::Library);
    let own_decoy = put(&mut game, P, "Island", Zone::Library);
    let next_opposing = put(&mut game, Q, "Walking Corpse", Zone::Library);
    let opposing_entry = put(&mut game, Q, "Grizzly Bears", Zone::Library);

    let mut zero = game.clone();
    let rng = zero.state.rng;
    cast_with_x(&mut zero, spell, &[]);
    settle(&mut zero);
    assert_eq!(zero.state.rng, rng);
    assert!(zero.observe(P).zone_reveals.is_empty());

    cast_with_x(&mut game, spell, &[one, two, protected]);
    pass_pair(&mut game);
    assert_eq!(game.object_view(one).zone, Zone::Exile);
    assert_eq!(game.object_view(two).zone, Zone::Exile);
    assert!(game.on_battlefield(protected));
    assert_eq!(game.object_view(own_decoy).zone, Zone::Library);
    assert_eq!(game.object_view(next_opposing).zone, Zone::Library);
    assert!(game.on_battlefield(own_entry));
    assert!(game.on_battlefield(opposing_entry));
    assert_eq!(game.observe(Q).zone_reveals.len(), 3);
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].life, 21);
}

#[test]
fn kari_zevs_expertise_steals_and_untaps_a_vehicle_before_the_free_cast() {
    let mut game = scenario(P);
    let expertise = put(&mut game, P, "Kari Zev's Expertise", Zone::Hand);
    let vehicle = put(&mut game, Q, "Cultivator's Caravan", Zone::Battlefield);
    game.state.objects[vehicle as usize].tapped = true;
    let free = put(&mut game, P, "Mind Stone", Zone::Hand);
    let expensive = put(&mut game, P, "Divination", Zone::Hand);
    let land = put(&mut game, P, "Island", Zone::Hand);
    cast(&mut game, expertise, Some(Target::Card(vehicle)));
    pass_pair(&mut game);
    assert!(matches!(
        game.state.pending,
        Pending::ResolutionCasts { .. }
    ));
    assert_eq!(game.object_view(vehicle).controller, P);
    assert!(!game.object_view(vehicle).tapped);
    assert!(game.keywords(vehicle).contains(Keywords::HASTE));
    assert!(game.observe(Q).resolution_free_casts.is_none());

    for card in [land, expensive] {
        let action = free_cast(&game, card);
        reject(&mut game, action);
    }
    let mut decline = game.clone();
    act(&mut decline, Action::FinishResolutionCasts);
    assert_eq!(decline.object_view(free).zone, Zone::Hand);
    assert_eq!(decline.object_view(vehicle).controller, P);

    let action = free_cast(&game, free);
    act(&mut game, action);
    finish_free_cast(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(free).zone, Zone::Battlefield);
    game.finish_cleanup();
    assert_eq!(game.object_view(vehicle).controller, Q);
}

#[test]
fn kari_zev_creates_an_attacking_ragavan_and_exiles_it_this_combat() {
    let mut game = scenario(P);
    let kari = put(&mut game, P, "Kari Zev, Skyship Raider", Zone::Battlefield);
    let island = put(&mut game, P, "Island", Zone::Battlefield);
    let bounce = put(&mut game, P, "Unsummon", Zone::Hand);
    let gideon = put(&mut game, Q, "Gideon of the Trials", Zone::Battlefield);
    game.add_counter(gideon, CounterKind::Loyalty, 5);
    assert!(
        game.keywords(kari)
            .contains(Keywords::FIRST_STRIKE.union(Keywords::MENACE))
    );
    start_attack(&mut game, &[kari]);
    pass_pair(&mut game);
    let defender = CombatDefender::Planeswalker(game.object_ref(gideon));
    act(&mut game, Action::ChooseEntryAttackingDefender { defender });
    let token = game.controlled_token_ids(P).next().unwrap();
    let view = game.object_view(token);
    assert_eq!(view.card, Card::from_catalogue_id(17719));
    assert!(view.is_legendary() && view.tapped);
    assert_eq!(stats(&game, token), (2, 1));
    assert_eq!(game.declared_attackers_this_turn(P), 1);
    assert!(
        game.state
            .attackers
            .iter()
            .any(|row| row.card == token && row.defender == Some(defender))
    );
    act(&mut game, Action::TapMana { card: island });
    cast(&mut game, bounce, Some(Target::Card(kari)));
    settle(&mut game);
    assert_eq!(game.object_view(kari).zone, Zone::Hand);
    reach(&mut game, |game| {
        game.state.step == Step::EndCombat && !game.state.stack.is_empty()
    });
    assert_eq!(game.counter_count(gideon, CounterKind::Loyalty), 3);
    assert!(game.on_battlefield(token));
    settle(&mut game);
    assert!(!game.on_battlefield(token));
}

#[test]
fn perilous_predicament_collects_both_choices_before_one_sacrifice() {
    let mut game = scenario(P);
    let spell = put(&mut game, P, "Perilous Predicament", Zone::Hand);
    let artifact = put(&mut game, Q, "Gingerbrute", Zone::Battlefield);
    let plain = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    let wrong = put(&mut game, Q, "Mind Stone", Zone::Battlefield);
    let spare = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    let own = put(&mut game, P, "Gingerbrute", Zone::Battlefield);
    cast(&mut game, spell, None);
    pass_pair(&mut game);
    assert_eq!(game.actor(), Some(Q));
    for card in [wrong, own] {
        let action = sacrifice(&game, card);
        reject(&mut game, action);
    }
    let first = sacrifice(&game, artifact);
    let second = sacrifice(&game, plain);
    let mut opposite_order = game.clone();
    act(&mut game, first.clone());
    assert!(game.on_battlefield(artifact) && game.on_battlefield(plain));
    act(&mut game, second.clone());
    act(&mut opposite_order, second);
    assert!(opposite_order.on_battlefield(artifact) && opposite_order.on_battlefield(plain));
    act(&mut opposite_order, first);
    for branch in [&game, &opposite_order] {
        assert_eq!(branch.object_view(artifact).zone, Zone::Graveyard);
        assert_eq!(branch.object_view(plain).zone, Zone::Graveyard);
        assert!(branch.on_battlefield(wrong) && branch.on_battlefield(spare));
    }
}

#[test]
fn pias_revolution_uses_the_actual_graveyard_owner_and_opponents_choice() {
    let mut game = scenario(P);
    let pia = put(&mut game, P, "Pia's Revolution", Zone::Battlefield);
    let own = put(&mut game, P, "Gingerbrute", Zone::Battlefield);
    let opposite = put(&mut game, Q, "Gingerbrute", Zone::Battlefield);
    let decoy = put(&mut game, P, "Gingerbrute", Zone::Graveyard);
    let swap = put(&mut game, P, "Switcheroo", Zone::Hand);
    let sweep = put(&mut game, P, "Cleansing Nova", Zone::Hand);
    announce(
        &mut game,
        swap,
        &[Target::Card(own), Target::Card(opposite)],
    );
    settle(&mut game);
    assert_eq!(game.object_view(own).controller, Q);
    assert_eq!(game.object_view(opposite).controller, P);
    sweep_artifacts(&mut game, sweep);
    let p = Action::ChooseTarget {
        target: Target::Player(P),
    };
    reject(&mut game, p);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(Q),
        },
    );
    assert_eq!(game.state.stack.len(), 1);
    assert_eq!(game.object_view(pia).zone, Zone::Graveyard);
    pass_pair(&mut game);
    assert_eq!(game.actor(), Some(Q));

    let mut damage = game.clone();
    act(&mut damage, Action::ChooseOptional { accept: true });
    assert_eq!(damage.state.players[Q.index()].life, 17);
    assert_eq!(damage.object_view(own).zone, Zone::Graveyard);
    act(&mut game, Action::ChooseOptional { accept: false });
    assert_eq!(game.state.players[Q.index()].life, 20);
    assert_eq!(game.object_view(own).zone, Zone::Hand);
    assert_eq!(game.object_view(decoy).zone, Zone::Graveyard);
    assert_eq!(game.object_view(opposite).zone, Zone::Graveyard);
}

#[test]
fn quicksmith_rebel_grants_the_artifact_its_own_damage_ability() {
    let mut game = scenario(P);
    let rebel = put(&mut game, P, "Quicksmith Rebel", Zone::Hand);
    let recipient = put(&mut game, P, "Short Bow", Zone::Battlefield);
    let foreign = put(&mut game, Q, "Short Bow", Zone::Battlefield);
    let bounce = put(&mut game, P, "Unsummon", Zone::Hand);
    cast(&mut game, rebel, None);
    pass_pair(&mut game);
    reject(&mut game, target(foreign));
    act(&mut game, target(recipient));
    pass_pair(&mut game);
    let object = game.object_ref(recipient);
    let activate = game.legal_actions().into_iter().find(|action| {
        matches!(*action, Action::AnnounceSelfGrantedAbility { source, .. } if source == object)
    }).unwrap();
    let mut vanished = game.clone();
    cast(&mut vanished, bounce, Some(Target::Card(rebel)));
    settle(&mut vanished);
    reject(&mut vanished, activate.clone());

    act(&mut game, activate);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(Q),
        },
    );
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    assert!(game.object_view(recipient).tapped);
    assert_eq!(
        game.state.stack.last().unwrap().source.unwrap().object,
        object
    );
    cast(&mut game, bounce, Some(Target::Card(rebel)));
    settle(&mut game);
    assert_eq!(game.object_view(rebel).zone, Zone::Hand);
    assert_eq!(game.state.players[Q.index()].life, 18);
}

#[test]
fn secret_salvage_exiles_then_reveals_any_number_only_from_own_library() {
    let mut game = scenario(P);
    let spell = put(&mut game, P, "Secret Salvage", Zone::Hand);
    let source = put(&mut game, P, "Gingerbrute", Zone::Graveyard);
    let others = [(); 5].map(|_| put(&mut game, P, "Gingerbrute", Zone::Library));
    let other_name = put(&mut game, P, "Grizzly Bears", Zone::Library);
    let hand = put(&mut game, P, "Gingerbrute", Zone::Hand);
    let foreign = put(&mut game, Q, "Gingerbrute", Zone::Library);
    let foreign_grave = put(&mut game, Q, "Gingerbrute", Zone::Graveyard);
    let land = put(&mut game, P, "Forest", Zone::Graveyard);
    act(&mut game, Action::AnnounceCast { card: spell });
    reject(&mut game, target(foreign_grave));
    reject(&mut game, target(land));
    act(&mut game, target(source));
    pay(&mut game);
    let rng = game.state.rng;
    pass_pair(&mut game);
    assert_eq!(game.object_view(source).zone, Zone::Exile);
    assert!(game.observe(Q).search_choice.is_none());
    for card in [other_name, hand, foreign] {
        reject(&mut game, Action::ChooseSearch { card });
    }
    let mut none = game.clone();
    act(&mut none, Action::FinishSearch);
    assert_ne!(none.state.rng, rng);
    assert!(none.observe(Q).zone_reveals.is_empty());
    for card in others {
        act(&mut game, Action::ChooseSearch { card });
        assert_eq!(game.object_view(card).zone, Zone::Library);
    }
    assert!(game.observe(Q).zone_reveals.is_empty());
    act(&mut game, Action::FinishSearch);
    let view = game.observe(Q);
    assert_eq!(view.zone_reveals.len(), 5);
    for card in others {
        assert_eq!(game.object_view(card).zone, Zone::Hand);
        assert!(view.known_hand.contains(&game.object_ref(card)));
    }
    assert_eq!(game.object_view(foreign).zone, Zone::Library);
    assert!(!view.known_hand.contains(&game.object_ref(hand)));
}

#[test]
fn yahennis_expertise_shrinks_the_board_before_its_nested_cast_and_sbas() {
    let mut game = scenario(P);
    let expertise = put(&mut game, P, "Yahenni's Expertise", Zone::Hand);
    let own = put(&mut game, P, "Llanowar Elves", Zone::Battlefield);
    let opposing = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    let surviving = put(&mut game, Q, "Serra Angel", Zone::Battlefield);
    let free = put(&mut game, P, "Village Rites", Zone::Hand);
    let over_limit = put(&mut game, P, "Hill Giant", Zone::Hand);
    cast(&mut game, expertise, None);
    pass_pair(&mut game);
    assert!(matches!(
        game.state.pending,
        Pending::ResolutionCasts { .. }
    ));
    assert!(game.on_battlefield(own) && game.on_battlefield(opposing));
    assert_eq!(stats(&game, surviving), (1, 1));
    let bad = free_cast(&game, over_limit);
    reject(&mut game, bad);

    let mut decline = game.clone();
    act(&mut decline, Action::FinishResolutionCasts);
    assert_eq!(decline.object_view(own).zone, Zone::Graveyard);
    assert_eq!(decline.object_view(free).zone, Zone::Hand);

    let action = free_cast(&game, free);
    act(&mut game, action);
    let object = game.object_ref(own);
    act(&mut game, Action::ChooseAdditionalCost { object });
    finish_free_cast(&mut game);
    assert_eq!(game.object_view(own).zone, Zone::Graveyard);
    assert_eq!(game.object_view(opposing).zone, Zone::Graveyard);
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 2);
}
