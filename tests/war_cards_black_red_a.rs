//! WAR black and red card scenarios for attack, entry, death, and hand effects.
use crate::support::*;
use rustmage as _;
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

fn activate(game: &mut Game, card: CardId) {
    act(
        game,
        Action::AnnounceActivate {
            card,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
}

fn pay_if_needed(game: &mut Game) {
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
}

fn order_triggers(game: &mut Game) {
    while matches!(game.state.pending, Pending::OrderTriggers { .. }) {
        choose(game, |action| matches!(action, Action::PutTrigger { .. }));
    }
}

fn attack(game: &mut Game, card: CardId) {
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    act(game, Action::Attack { card });
    act(game, Action::FinishAttackers);
}

fn armysize(game: &Game, player: Player) -> (CardId, i128) {
    let army = game
        .controlled_token_ids(player)
        .find(|&id| game.has_subtype(id, "Zombie") && game.has_subtype(id, "Army"))
        .expect("controlled Zombie Army token");
    (army, stats(game, army).0)
}

fn loyalty(game: &mut Game, owner: Player, name: &str) -> CardId {
    let card = put(game, owner, name, Zone::Battlefield);
    game.add_counter(card, CounterKind::Loyalty, 6);
    card
}

#[test]
fn banehound_attacks_immediately_and_gains_life() {
    let mut game = scenario(P);
    let hound = cast_named(&mut game, "Banehound", None);
    settle(&mut game);
    assert_eq!(stats(&game, hound), (1, 1));
    assert!(game.state.objects[hound as usize].summoning_sick);
    attack(&mut game, hound);
    pass_pair(&mut game);
    act(&mut game, Action::FinishBlockers);
    pass_pair(&mut game);
    assert_eq!(
        (game.state.players[0].life, game.state.players[1].life),
        (21, 19)
    );
}

#[test]
fn charity_extractor_has_a_five_toughness_lifelink_body() {
    let mut game = scenario(P);
    let extractor = cast_named(&mut game, "Charity Extractor", None);
    settle(&mut game);
    assert_eq!(stats(&game, extractor), (1, 5));
    let source = game.damage_source(extractor);
    game.apply_damage_batch(&[DamageEvent {
        source,
        target: Target::Player(Q),
        amount: 1,
        combat: false,
        preventable: true,
    }]);
    assert_eq!(
        (game.state.players[0].life, game.state.players[1].life),
        (21, 19)
    );
}

#[test]
fn lazotep_behemoth_casts_as_a_plain_zombie_hippo() {
    let mut game = scenario(P);
    let card = cast_named(&mut game, "Lazotep Behemoth", None);
    settle(&mut game);
    assert_eq!(stats(&game, card), (5, 4));
    assert!(game.has_subtype(card, "Zombie") && game.has_subtype(card, "Hippo"));
    assert_eq!(game.keywords(card), Keywords::NONE);
}

#[test]
fn entry_amass_creates_and_then_grows_the_same_zombie_army() {
    let mut game = scenario(P);
    cast_named(&mut game, "Lazotep Reaver", None);
    settle(&mut game);
    let (army, size) = armysize(&game, P);
    assert_eq!(size, 1);
    let exact = game.object_ref(army);
    cast_named(&mut game, "Invading Manticore", None);
    settle(&mut game);
    assert_eq!(armysize(&game, P), (army, 3));
    assert_eq!(game.object_ref(army), exact);
    assert_eq!(game.controlled_token_ids(P).count(), 1);
}

#[test]
fn death_amass_only_triggers_for_actual_deaths() {
    let mut game = scenario(P);
    let herald = cast_named(&mut game, "Herald of the Dreadhorde", None);
    settle(&mut game);
    let grim = cast_named(&mut game, "Grim Initiate", None);
    settle(&mut game);
    assert!(game.keywords(grim).contains(Keywords::FIRST_STRIKE));
    let mut exiled = game.clone();
    exiled.move_object(herald, Zone::Exile);
    exiled.move_object(grim, Zone::Exile);
    exiled.prepare_triggers();
    settle(&mut exiled);
    assert_eq!(exiled.controlled_token_ids(P).count(), 0);
    for (card, expected) in [(herald, 2), (grim, 3)] {
        game.move_object(card, Zone::Graveyard);
        game.prepare_triggers();
        settle(&mut game);
        assert_eq!(armysize(&game, P).1, expected);
    }
}

#[test]
fn bleeding_edge_amasses_with_no_target_but_fizzles_with_a_lost_target() {
    let mut root = scenario(P);
    let victim = put(&mut root, Q, "Bear Cub", Zone::Battlefield);
    let mut lost = root.clone();
    cast_named(&mut lost, "Bleeding Edge", Some(Target::Card(victim)));
    lost.move_object(victim, Zone::Exile);
    settle(&mut lost);
    assert_eq!(lost.controlled_token_ids(P).count(), 0);

    cast_named(&mut root, "Bleeding Edge", None);
    settle(&mut root);
    assert_eq!(armysize(&root, P).1, 2);
    assert_eq!(stats(&root, victim), (2, 2));
}

#[test]
fn bond_of_revival_returns_its_exact_creature_with_haste_through_the_next_turn() {
    let mut game = scenario(P);
    let creature = put(&mut game, P, "Bear Cub", Zone::Graveyard);
    let exact = game.object_ref(creature);
    cast_named(&mut game, "Bond of Revival", Some(Target::Card(creature)));
    settle(&mut game);
    assert_ne!(game.object_ref(creature), exact);
    assert_eq!(game.object_view(creature).zone, Zone::Battlefield);
    assert!(game.keywords(creature).contains(Keywords::HASTE));
    game.begin_step(Step::End);
    pass_pair(&mut game);
    assert_eq!(game.state.active, Q);
    assert!(game.keywords(creature).contains(Keywords::HASTE));
    game.begin_step(Step::End);
    pass_pair(&mut game);
    assert_eq!(game.state.active, P);
    assert!(!game.keywords(creature).contains(Keywords::HASTE));
}

#[test]
fn davriel_checks_the_opponents_hand_twice_and_targets_a_player_for_discard() {
    let mut game = scenario(Q);
    put(&mut game, P, "Davriel, Rogue Shadowmage", Zone::Battlefield);
    put(&mut game, Q, "Forest", Zone::Hand);
    game.begin_step(Step::Upkeep);
    game.prepare_triggers();
    let mut response = game.clone();
    response.draw_many(Q, 1);
    settle(&mut response);
    assert_eq!(response.state.players[1].life, 20);
    settle(&mut game);
    assert_eq!(game.state.players[1].life, 18);

    let mut main = scenario(P);
    let davriel = cast_named(&mut main, "Davriel, Rogue Shadowmage", None);
    settle(&mut main);
    assert_eq!(main.counter_count(davriel, CounterKind::Loyalty), 3);
    let discard = put(&mut main, Q, "Murder", Zone::Hand);
    activate(&mut main, davriel);
    act(
        &mut main,
        Action::ChooseTarget {
            target: Target::Player(Q),
        },
    );
    pay_if_needed(&mut main);
    pass_pair(&mut main);
    act(&mut main, Action::Discard { card: discard });
    assert_eq!(main.object_view(discard).zone, Zone::Graveyard);
    assert_eq!(main.counter_count(davriel, CounterKind::Loyalty), 2);
}

#[test]
fn shadowfugue_still_causes_life_loss_with_a_short_hand() {
    let mut game = scenario(P);
    let discard = put(&mut game, Q, "Forest", Zone::Hand);
    cast_named(&mut game, "Davriel's Shadowfugue", Some(Target::Player(Q)));
    pass_pair(&mut game);
    if matches!(game.state.pending, Pending::EffectDiscard { .. }) {
        act(&mut game, Action::Discard { card: discard });
    }
    settle(&mut game);
    assert_eq!(game.object_view(discard).zone, Zone::Graveyard);
    assert_eq!(game.state.players[1].life, 18);
}

#[test]
fn dreadhorde_invasion_amasses_on_upkeep_and_only_grants_declared_zombie_tokens_lifelink() {
    let mut game = scenario(P);
    cast_named(&mut game, "Dreadhorde Invasion", None);
    settle(&mut game);
    game.begin_step(Step::Upkeep);
    game.prepare_triggers();
    settle(&mut game);
    let (army, size) = armysize(&game, P);
    assert_eq!((game.state.players[0].life, size), (19, 1));
    game.add_counter(army, CounterKind::PlusOne, 5);
    game.state.objects[army as usize].summoning_sick = false;
    attack(&mut game, army);
    assert_eq!(
        game.state.stack.last().unwrap().entering_object,
        Some(game.object_ref(army))
    );
    settle(&mut game);
    assert!(game.keywords(army).contains(Keywords::LIFELINK));
}

#[test]
fn dreadmalkin_sacrifices_another_creature_or_a_planeswalker() {
    let mut game = scenario(P);
    let cat = cast_named(&mut game, "Dreadmalkin", None);
    settle(&mut game);
    assert!(game.keywords(cat).contains(Keywords::MENACE));
    let walker = loyalty(&mut game, P, "Vivien, Arkbow Ranger");
    activate(&mut game, cat);
    let own = game.object_ref(cat);
    reject(&mut game, Action::ChooseAdditionalCost { object: own });
    let object = game.object_ref(walker);
    act(&mut game, Action::ChooseAdditionalCost { object });
    pay_if_needed(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(walker).zone, Zone::Graveyard);
    assert_eq!(stats(&game, cat), (3, 3));
}

#[test]
fn duskmantle_operative_accepts_a_three_power_blocker_only() {
    let mut game = scenario(P);
    let attacker = put(&mut game, P, "Duskmantle Operative", Zone::Battlefield);
    let legal = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    let strong = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    game.add_counter(strong, CounterKind::PlusOne, 1);
    attack(&mut game, attacker);
    pass_pair(&mut game);
    reject(
        &mut game,
        Action::Block {
            attacker,
            blocker: strong,
        },
    );
    act(
        &mut game,
        Action::Block {
            attacker,
            blocker: legal,
        },
    );
}

#[test]
fn lilianas_triumph_checks_the_live_liliana_and_does_not_target() {
    let mut game = scenario(P);
    put(&mut game, Q, "Forest", Zone::Hand);
    let victim = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    let liliana = loyalty(&mut game, P, "Liliana, Dreadhorde General");
    cast_named(&mut game, "Liliana's Triumph", None);
    let mut without = game.clone();
    without.move_object(liliana, Zone::Exile);
    pass_pair(&mut without);
    if matches!(without.state.pending, Pending::EffectChoice { .. }) {
        let object = without.object_ref(victim);
        act(&mut without, Action::ChooseEffectObject { object });
    }
    settle(&mut without);
    assert_eq!(without.state.players[1].cards_discarded_this_turn, 0);

    pass_pair(&mut game);
    if matches!(game.state.pending, Pending::EffectChoice { .. }) {
        let object = game.object_ref(victim);
        act(&mut game, Action::ChooseEffectObject { object });
    }
    if matches!(game.state.pending, Pending::EffectDiscard { .. }) {
        choose(&mut game, |action| matches!(action, Action::Discard { .. }));
    }
    settle(&mut game);
    assert_eq!(game.object_view(victim).zone, Zone::Graveyard);
    assert_eq!(game.state.players[1].cards_discarded_this_turn, 1);
}

#[test]
fn massacre_girl_starts_a_death_chain_and_keeps_watching_after_she_leaves() {
    let mut game = scenario(P);
    let first = put(&mut game, Q, "Healer's Hawk", Zone::Battlefield);
    let second = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    let source = cast_named(&mut game, "Massacre Girl", None);
    pass_pair(&mut game);
    pass_pair(&mut game);
    assert_eq!(game.object_view(first).zone, Zone::Graveyard);
    assert_eq!(game.object_view(second).zone, Zone::Battlefield);
    game.move_object(source, Zone::Exile);
    game.prepare_triggers();
    order_triggers(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(second).zone, Zone::Graveyard);
}

#[test]
fn cruelty_exiles_an_indestructible_creature_reduced_to_zero_toughness() {
    let mut game = scenario(P);
    let victim = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    game.state.objects[victim as usize].gained_keywords = Keywords::INDESTRUCTIBLE;
    cast_named(
        &mut game,
        "Ob Nixilis's Cruelty",
        Some(Target::Card(victim)),
    );
    settle(&mut game);
    assert_eq!(game.object_view(victim).zone, Zone::Exile);
}

#[test]
fn shriekdiver_can_buy_haste_only_for_this_turn() {
    let mut game = scenario(P);
    let diver = cast_named(&mut game, "Shriekdiver", None);
    settle(&mut game);
    assert!(!game.keywords(diver).contains(Keywords::HASTE));
    activate(&mut game, diver);
    pay_if_needed(&mut game);
    settle(&mut game);
    assert!(
        game.keywords(diver)
            .contains(Keywords::FLYING.union(Keywords::HASTE))
    );
    game.begin_step(Step::End);
    pass_pair(&mut game);
    assert!(!game.keywords(diver).contains(Keywords::HASTE));
}

#[test]
fn tithebearer_giant_draws_then_loses_a_life() {
    let mut game = scenario(P);
    let giant = cast_named(&mut game, "Tithebearer Giant", None);
    settle(&mut game);
    assert_eq!(stats(&game, giant), (4, 5));
    assert_eq!(game.state.players[0].cards_drawn_this_turn, 1);
    assert_eq!(game.state.players[0].life, 19);
}

#[test]
fn toll_reveals_the_hand_and_amasses_even_without_a_nonland() {
    let mut game = scenario(P);
    let shown = put(&mut game, Q, "Forest", Zone::Hand);
    cast_named(&mut game, "Toll of the Invasion", Some(Target::Player(Q)));
    settle(&mut game);
    assert!(game.observe(P).known_hand.contains(&game.object_ref(shown)));
    assert_eq!(game.object_view(shown).zone, Zone::Hand);
    assert_eq!(armysize(&game, P).1, 1);
}

#[test]
fn vizier_grants_deathtouch_to_zombie_tokens_while_it_remains() {
    let mut game = scenario(P);
    let ordinary = put(&mut game, P, "Gravedigger", Zone::Battlefield);
    let vizier = cast_named(&mut game, "Vizier of the Scorpion", None);
    settle(&mut game);
    let (army, _) = armysize(&game, P);
    assert!(game.keywords(army).contains(Keywords::DEATHTOUCH));
    assert!(!game.keywords(ordinary).contains(Keywords::DEATHTOUCH));
    game.move_object(vizier, Zone::Graveyard);
    assert!(!game.keywords(army).contains(Keywords::DEATHTOUCH));
}

#[test]
fn finishers_target_includes_a_damaged_walker() {
    let mut game = scenario(P);
    let walker = loyalty(&mut game, Q, "Vivien, Arkbow Ranger");
    let undamaged = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    let shock = put(&mut game, P, "Shock", Zone::Hand);
    cast(&mut game, shock, Some(Target::Card(walker)));
    settle(&mut game);
    cast_named(&mut game, "Vraska's Finisher", None);
    pass_pair(&mut game);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(undamaged),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(walker),
        },
    );
    settle(&mut game);
    assert_eq!(game.object_view(walker).zone, Zone::Graveyard);
}

#[test]
fn ahn_crop_invader_only_has_first_strike_on_its_turn_and_cannot_sacrifice_itself() {
    let mut game = scenario(P);
    let invader = cast_named(&mut game, "Ahn-Crop Invader", None);
    settle(&mut game);
    let victim = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    assert!(game.keywords(invader).contains(Keywords::FIRST_STRIKE));
    activate(&mut game, invader);
    let object = game.object_ref(invader);
    reject(&mut game, Action::ChooseAdditionalCost { object });
    let object = game.object_ref(victim);
    act(&mut game, Action::ChooseAdditionalCost { object });
    pay_if_needed(&mut game);
    settle(&mut game);
    assert_eq!(stats(&game, invader), (4, 2));
    game.begin_step(Step::End);
    pass_pair(&mut game);
    assert_eq!(stats(&game, invader), (2, 2));
    assert!(!game.keywords(invader).contains(Keywords::FIRST_STRIKE));
}

#[test]
fn blindblast_stops_blocks_and_draws_even_if_damage_is_prevented() {
    let mut game = scenario(P);
    let attacker = put(&mut game, P, "Hill Giant", Zone::Battlefield);
    let blocker = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    game.add_counter(blocker, CounterKind::Shield, 1);
    cast_named(&mut game, "Blindblast", Some(Target::Card(blocker)));
    settle(&mut game);
    assert_eq!(game.object_view(blocker).damage, 0);
    assert_eq!(game.counter_count(blocker, CounterKind::Shield), 0);
    assert_eq!(game.state.players[0].cards_drawn_this_turn, 1);
    attack(&mut game, attacker);
    pass_pair(&mut game);
    reject(&mut game, Action::Block { attacker, blocker });
}

#[test]
fn goblin_assault_team_leaves_a_counter_on_its_controllers_creature() {
    let mut game = scenario(P);
    let team = cast_named(&mut game, "Goblin Assault Team", None);
    settle(&mut game);
    let ally = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    assert!(game.keywords(team).contains(Keywords::HASTE));
    game.move_object(team, Zone::Graveyard);
    game.prepare_triggers();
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
    settle(&mut game);
    assert_eq!(game.counter_count(ally, CounterKind::PlusOne), 1);
}
