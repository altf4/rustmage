//! Played M19 black and red costs, exact tokens, and resolution continuations.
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

fn enters(game: &mut Game, name: &str) -> CardId {
    let card = cast_named(game, name, None);
    settle(game);
    card
}

fn activation(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}

fn target(game: &mut Game, target: Target) {
    act(game, Action::ChooseTarget { target });
}

fn additional(game: &Game, card: CardId) -> Action {
    Action::ChooseAdditionalCost {
        object: game.object_ref(card),
    }
}

fn choose_additional(game: &mut Game, card: CardId) {
    let action = additional(game, card);
    act(game, action);
}

fn pay_if_needed(game: &mut Game) {
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
}

fn token(game: &Game, factory: u16) -> CardId {
    let token = Card::from_catalogue_id(factory);
    game.controlled_token_ids(P)
        .find(|&id| game.object_view(id).card == token)
        .expect("printed token under the controller")
}

fn sacrifice(game: &mut Game, card: CardId) {
    let object = game.object_ref(card);
    choose(game, |action| {
        matches!(
            action,
            Action::Sacrifice { object: chosen } | Action::ChooseEffectObject { object: chosen } if *chosen == object
        )
    });
}

#[test]
fn abnormal_endurance_buffs_and_returns_a_dead_creature_tapped_to_its_owner() {
    let mut game = scenario(P);
    let card = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    let original = game.object_ref(card);
    game.change_controller(original, P);
    cast_named(&mut game, "Abnormal Endurance", Some(Target::Card(card)));
    settle(&mut game);
    assert_eq!(stats(&game, card), (4, 2));
    cast_named(&mut game, "Shock", Some(Target::Card(card)));
    settle(&mut game);
    let returned = game.object_view(card);
    assert_eq!((returned.zone, returned.controller), (Zone::Battlefield, Q));
    assert_ne!(returned.reference, original);
    assert!(returned.tapped);
    assert_eq!(stats(&game, card), (2, 2));
}

#[test]
fn blood_divination_and_demon_of_catastrophes_require_a_creature_cost() {
    for name in ["Blood Divination", "Demon of Catastrophes"] {
        let mut game = scenario(P);
        let spell = put(&mut game, P, name, Zone::Hand);
        let land = put(&mut game, P, "Forest", Zone::Battlefield);
        reject(&mut game, Action::AnnounceCast { card: spell });
        let donor = put(&mut game, P, "Bear Cub", Zone::Battlefield);
        act(&mut game, Action::AnnounceCast { card: spell });
        let illegal = additional(&game, land);
        reject(&mut game, illegal);
        choose_additional(&mut game, donor);
        pay_if_needed(&mut game);
        assert_eq!(game.object_view(donor).zone, Zone::Graveyard);
        settle(&mut game);
        if name == "Blood Divination" {
            assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 3);
        } else {
            assert_eq!(stats(&game, spell), (6, 6));
            assert!(
                game.keywords(spell)
                    .contains(Keywords::FLYING.union(Keywords::TRAMPLE))
            );
        }
    }
}

#[test]
fn bone_dragon_exiles_seven_other_own_graveyard_cards_before_returning_tapped() {
    let mut game = scenario(P);
    let dragon = put(&mut game, P, "Bone Dragon", Zone::Graveyard);
    let foreign = put(&mut game, Q, "Forest", Zone::Graveyard);
    let mut cards = (0..6)
        .map(|_| put(&mut game, P, "Forest", Zone::Graveyard))
        .collect::<Vec<_>>();
    let announce = activation(dragon, 0);
    reject(&mut game, announce.clone());
    cards.push(put(&mut game, P, "Forest", Zone::Graveyard));
    act(&mut game, announce);
    for illegal in [dragon, foreign] {
        let choice = additional(&game, illegal);
        reject(&mut game, choice);
    }
    for &card in &cards {
        choose_additional(&mut game, card);
    }
    pay_if_needed(&mut game);
    assert!(
        cards
            .iter()
            .all(|&card| game.object_view(card).zone == Zone::Exile)
    );
    settle(&mut game);
    let dragon = game.object_view(dragon);
    assert_eq!(dragon.zone, Zone::Battlefield);
    assert!(dragon.tapped && dragon.keywords.contains(Keywords::FLYING));
}

#[test]
fn catalyst_elemental_sacrifices_the_source_for_immediate_red_mana() {
    let mut game = scenario(P);
    let source = enters(&mut game, "Catalyst Elemental");
    game.state.players[P.index()].mana = [0; 6];
    choose(&mut game, |action| {
        matches!(
            action, Action::ActivateMana { card, production: [0, 0, 0, 2, 0, 0], .. } if *card == source
        )
    });
    assert_eq!(game.object_view(source).zone, Zone::Graveyard);
    assert_eq!(game.state.players[P.index()].mana, [0, 0, 0, 2, 0, 0]);
    assert!(game.state.stack.is_empty());
}

#[test]
fn dark_dweller_oracle_can_pay_itself_and_play_the_exact_exiled_land() {
    let mut game = scenario(P);
    let source = enters(&mut game, "Dark-Dweller Oracle");
    let land = put(&mut game, P, "Forest", Zone::Library);
    act(&mut game, activation(source, 0));
    choose_additional(&mut game, source);
    pay_if_needed(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(source).zone, Zone::Graveyard);
    assert_eq!(game.object_view(land).zone, Zone::Exile);
    act(&mut game, Action::PlayLand { card: land });
    assert_eq!(game.object_view(land).zone, Zone::Battlefield);
}

#[test]
fn demanding_dragon_offers_the_target_opponent_the_sacrifice_or_damage() {
    let mut game = scenario(P);
    let victim = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    let flying = cast_named(&mut game, "Demanding Dragon", None);
    pass_pair(&mut game);
    target(&mut game, Target::Player(Q));
    pass_pair(&mut game);
    assert_eq!(game.actor(), Some(Q));
    assert!(game.keywords(flying).contains(Keywords::FLYING));
    let mut declined = game.clone();
    act(&mut declined, Action::DeclineResolutionMana);
    settle(&mut declined);
    assert_eq!(declined.state.players[Q.index()].life, 15);
    assert_eq!(declined.object_view(victim).zone, Zone::Battlefield);
    choose_additional(&mut game, victim);
    act(&mut game, Action::PayResolutionMana { payment: [0; 6] });
    settle(&mut game);
    assert_eq!(game.object_view(victim).zone, Zone::Graveyard);
    assert_eq!(game.state.players[Q.index()].life, 20);
}

#[test]
fn dismissive_pyromancer_pays_the_discard_or_the_exact_source_as_separate_costs() {
    let mut game = scenario(P);
    let source = enters(&mut game, "Dismissive Pyromancer");
    game.state.objects[source as usize].summoning_sick = false;
    let discard = put(&mut game, P, "Forest", Zone::Hand);
    let victim = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    let mut loot = game.clone();
    act(&mut loot, activation(source, 0));
    choose_additional(&mut loot, discard);
    pay_if_needed(&mut loot);
    settle(&mut loot);
    assert_eq!(loot.object_view(discard).zone, Zone::Graveyard);
    assert!(loot.object_view(source).tapped);
    assert_eq!(loot.state.players[P.index()].cards_drawn_this_turn, 1);

    act(&mut game, activation(source, 1));
    target(&mut game, Target::Card(victim));
    pay_if_needed(&mut game);
    assert_eq!(game.object_view(source).zone, Zone::Graveyard);
    settle(&mut game);
    assert_eq!(game.object_view(victim).zone, Zone::Graveyard);
    assert_eq!(game.object_view(discard).zone, Zone::Hand);
}

#[test]
fn doublecast_ignores_creature_casts_and_retargets_one_copy_of_the_first_instant() {
    for name in ["Doublecast", "Teach by Example", "Galvanic Iteration"] {
        let mut game = scenario(P);
        enters(&mut game, name);
        enters(&mut game, "Bear Cub");
        cast_named(&mut game, "Shock", Some(Target::Player(Q)));
        pass_pair(&mut game);
        act(
            &mut game,
            Action::SetStackTarget {
                index: 0,
                target: Target::Player(P),
            },
        );
        act(&mut game, Action::FinishStackTargets);
        settle(&mut game);
        assert_eq!(game.state.players[P.index()].life, 18);
        assert_eq!(game.state.players[Q.index()].life, 18);
        cast_named(&mut game, "Shock", Some(Target::Player(Q)));
        settle(&mut game);
        assert_eq!(game.state.players[Q.index()].life, 16);
    }
}

#[test]
fn dragon_egg_defends_and_its_exact_death_token_flies_and_pumps() {
    let mut game = scenario(P);
    let egg = enters(&mut game, "Dragon Egg");
    assert!(game.keywords(egg).contains(Keywords::DEFENDER));
    assert_eq!(stats(&game, egg), (0, 2));
    cast_named(&mut game, "Shock", Some(Target::Card(egg)));
    settle(&mut game);
    let dragon = token(&game, 11894);
    assert_eq!(stats(&game, dragon), (2, 2));
    assert!(game.has_subtype(dragon, "Dragon"));
    assert_eq!(game.object_view(dragon).colors, 8);
    assert!(game.keywords(dragon).contains(Keywords::FLYING));
    act(&mut game, activation(dragon, 0));
    pay_if_needed(&mut game);
    settle(&mut game);
    assert_eq!(stats(&game, dragon), (3, 2));
    game.finish_cleanup();
    assert_eq!(stats(&game, dragon), (2, 2));
}

#[test]
fn fell_specter_makes_the_opponent_discard_then_observes_each_further_discard() {
    let mut game = scenario(P);
    let discards = [0, 1, 2].map(|_| put(&mut game, Q, "Forest", Zone::Hand));
    let source = cast_named(&mut game, "Fell Specter", None);
    pass_pair(&mut game);
    target(&mut game, Target::Player(Q));
    pass_pair(&mut game);
    act(&mut game, Action::Discard { card: discards[0] });
    settle(&mut game);
    assert!(game.keywords(source).contains(Keywords::FLYING));
    assert_eq!(game.state.players[Q.index()].life, 18);
    cast_named(&mut game, "Mind Rot", Some(Target::Player(Q)));
    pass_pair(&mut game);
    for card in &discards[1..] {
        act(&mut game, Action::Discard { card: *card });
    }
    while matches!(game.state.pending, Pending::OrderTriggers { .. }) {
        choose(&mut game, |action| {
            matches!(action, Action::PutTrigger { .. })
        });
    }
    settle(&mut game);
    assert_eq!(game.state.players[Q.index()].life, 14);
}

#[test]
fn fraying_omnipotence_applies_three_half_up_cohorts_in_printed_order() {
    half_choices("Fraying Omnipotence", true);
}

#[test]
fn pox_plague_rounds_down_at_each_step_and_counts_noncreatures() {
    half_choices("Pox Plague", false);
}

fn half_choices(name: &str, round_up: bool) {
    let mut game = scenario(P);
    game.state.players[P.index()].life = 19;
    game.state.players[Q.index()].life = 21;
    let own_hands = [0, 1, 2].map(|_| put(&mut game, P, "Forest", Zone::Hand));
    let enemy_hand = put(&mut game, Q, "Forest", Zone::Hand);
    let own_board = [0, 1, 2].map(|_| put(&mut game, P, "Bear Cub", Zone::Battlefield));
    let enemy_board = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    let land = put(&mut game, P, "Forest", Zone::Battlefield);
    cast_named(&mut game, name, None);
    pass_pair(&mut game);
    assert_eq!(
        (game.state.players[0].life, game.state.players[1].life),
        if round_up { (9, 10) } else { (10, 11) }
    );
    assert_eq!(game.object_view(own_board[0]).zone, Zone::Battlefield);
    act(&mut game, Action::Discard { card: own_hands[0] });
    if round_up {
        for card in [own_hands[1], enemy_hand] {
            act(&mut game, Action::Discard { card });
        }
        let object = game.object_ref(land);
        reject(&mut game, Action::Sacrifice { object });
        for card in [own_board[0], own_board[1], enemy_board] {
            sacrifice(&mut game, card);
        }
    } else {
        for card in [own_hands[1], enemy_hand] {
            assert_eq!(game.object_view(card).zone, Zone::Hand);
        }
        // Half of four permanents, including the land. The opponent
        // has a single permanent so they sacrifice nothing.
        sacrifice(&mut game, land);
        sacrifice(&mut game, own_board[0]);
    }
    settle(&mut game);
    assert_eq!(game.object_view(own_hands[2]).zone, Zone::Hand);
    assert_eq!(game.object_view(own_board[2]).zone, Zone::Battlefield);
    assert_eq!(game.object_view(own_board[0]).zone, Zone::Graveyard);
    assert_eq!(
        game.object_view(enemy_board).zone,
        if round_up {
            Zone::Graveyard
        } else {
            Zone::Battlefield
        }
    );
    assert_eq!(
        game.object_view(land).zone,
        if round_up {
            Zone::Battlefield
        } else {
            Zone::Graveyard
        }
    );
}

#[test]
fn goblin_instigator_enters_with_the_printed_goblin_companion() {
    let mut game = scenario(P);
    let source = enters(&mut game, "Goblin Instigator");
    let goblin = token(&game, 5324);
    assert_eq!(stats(&game, source), (1, 1));
    assert_eq!(stats(&game, goblin), (1, 1));
    assert_eq!(game.object_view(goblin).colors, 8);
    assert!(game.has_subtype(goblin, "Goblin"));
}

#[test]
fn goblin_trashmaster_buffs_other_goblins_and_can_sacrifice_itself() {
    let mut game = scenario(P);
    let friendly = put(&mut game, P, "Goblin Piker", Zone::Battlefield);
    let enemy = put(&mut game, Q, "Goblin Piker", Zone::Battlefield);
    let artifact = put(&mut game, Q, "Candy Trail", Zone::Battlefield);
    let source = enters(&mut game, "Goblin Trashmaster");
    assert_eq!(stats(&game, source), (3, 3));
    assert_eq!(stats(&game, friendly), (3, 2));
    assert_eq!(stats(&game, enemy), (2, 1));
    act(&mut game, activation(source, 0));
    target(&mut game, Target::Card(artifact));
    choose_additional(&mut game, source);
    pay_if_needed(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(source).zone, Zone::Graveyard);
    assert_eq!(game.object_view(artifact).zone, Zone::Graveyard);
    assert_eq!(stats(&game, friendly), (2, 1));
}

#[test]
fn grasping_scoundrel_has_one_extra_power_only_while_attacking() {
    let mut game = scenario(P);
    let source = enters(&mut game, "Grasping Scoundrel");
    assert_eq!(stats(&game, source), (1, 1));
    game.state.objects[source as usize].summoning_sick = false;
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    act(&mut game, Action::Attack { card: source });
    act(&mut game, Action::FinishAttackers);
    assert_eq!(stats(&game, source), (2, 1));
    let exact = game.object_ref(source);
    game.remove_from_combat(source, exact);
    assert_eq!(stats(&game, source), (1, 1));
}

#[test]
fn graveyard_marshal_exiles_a_creature_as_cost_and_creates_a_tapped_zombie() {
    let mut game = scenario(P);
    let source = enters(&mut game, "Graveyard Marshal");
    let creature = put(&mut game, P, "Bear Cub", Zone::Graveyard);
    let land = put(&mut game, P, "Forest", Zone::Graveyard);
    let foreign = put(&mut game, Q, "Bear Cub", Zone::Graveyard);
    act(&mut game, activation(source, 0));
    for card in [land, foreign] {
        let wrong = additional(&game, card);
        reject(&mut game, wrong);
    }
    choose_additional(&mut game, creature);
    pay_if_needed(&mut game);
    settle(&mut game);
    let zombie = token(&game, 5258);
    assert_eq!(game.object_view(creature).zone, Zone::Exile);
    assert!(game.object_view(zombie).tapped);
    assert_eq!(stats(&game, zombie), (2, 2));
}

#[test]
fn open_the_graves_creates_a_zombie_only_for_a_controlled_nontoken_death() {
    let mut game = scenario(P);
    enters(&mut game, "Open the Graves");
    let own = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    for card in [enemy, own] {
        cast_named(&mut game, "Shock", Some(Target::Card(card)));
        settle(&mut game);
        assert_eq!(
            game.controlled_token_ids(P).count(),
            usize::from(card == own)
        );
    }
    let existing = token(&game, 5258);
    cast_named(&mut game, "Shock", Some(Target::Card(existing)));
    settle(&mut game);
    assert_eq!(game.controlled_token_ids(P).count(), 0);
}

#[test]
fn ravenous_harpy_sacrifices_another_creature_and_puts_a_counter_on_itself() {
    let mut game = scenario(P);
    let harpy = enters(&mut game, "Ravenous Harpy");
    reject(&mut game, activation(harpy, 0));
    let donor = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    act(&mut game, activation(harpy, 0));
    let illegal = additional(&game, harpy);
    reject(&mut game, illegal);
    choose_additional(&mut game, donor);
    pay_if_needed(&mut game);
    settle(&mut game);
    assert!(game.keywords(harpy).contains(Keywords::FLYING));
    assert_eq!(game.counter_count(harpy, CounterKind::PlusOne), 1);
    assert_eq!(game.object_view(donor).zone, Zone::Graveyard);
}

#[test]
fn sparktongue_dragon_targets_only_after_optional_resolution_payment() {
    let mut game = scenario(P);
    let dragon = cast_named(&mut game, "Sparktongue Dragon", None);
    pass_pair(&mut game);
    assert!(game.keywords(dragon).contains(Keywords::FLYING));
    assert_eq!(game.state.stack.last().unwrap().targets.len(), 0);
    pass_pair(&mut game);
    let mut declined = game.clone();
    act(&mut declined, Action::DeclineResolutionMana);
    settle(&mut declined);
    assert_eq!(declined.state.players[Q.index()].life, 20);
    act(
        &mut game,
        Action::PayResolutionMana {
            payment: [0, 0, 0, 1, 0, 2],
        },
    );
    target(&mut game, Target::Player(Q));
    settle(&mut game);
    assert_eq!(game.state.players[Q.index()].life, 17);
}

#[test]
fn spit_flame_deals_four_then_returns_for_red_when_a_dragon_enters() {
    let mut game = scenario(P);
    let victim = put(&mut game, Q, "Colossal Dreadmaw", Zone::Battlefield);
    let flame = cast_named(&mut game, "Spit Flame", Some(Target::Card(victim)));
    settle(&mut game);
    assert_eq!(game.object_view(victim).damage, 4);
    cast_named(&mut game, "Shivan Dragon", None);
    pass_pair(&mut game);
    pass_pair(&mut game);
    let mut declined = game.clone();
    act(&mut declined, Action::DeclineResolutionMana);
    settle(&mut declined);
    assert_eq!(declined.object_view(flame).zone, Zone::Graveyard);
    act(
        &mut game,
        Action::PayResolutionMana {
            payment: [0, 0, 0, 1, 0, 0],
        },
    );
    settle(&mut game);
    assert_eq!(game.object_view(flame).zone, Zone::Hand);
}

#[test]
fn thud_uses_actual_sacrificed_power_and_preserves_the_chosen_recipient() {
    let mut game = scenario(P);
    let donor = put(&mut game, P, "Colossal Dreadmaw", Zone::Battlefield);
    game.add_counter(donor, CounterKind::PlusOne, 1);
    let spell = put(&mut game, P, "Thud", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: spell });
    target(&mut game, Target::Player(Q));
    choose_additional(&mut game, donor);
    pay_if_needed(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(donor).zone, Zone::Graveyard);
    assert_eq!(game.state.players[Q.index()].life, 13);
}
