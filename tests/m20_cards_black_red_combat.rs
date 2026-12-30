//! Black and red Core Set 2020 combat and creature ability scenarios.

use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn enter(game: &mut Game, name: &str) -> CardId {
    let id = put(game, P, name, Zone::Hand);
    cast(game, id, None);
    pass_pair(game);
    assert_eq!(game.object_view(id).zone, Zone::Battlefield);
    id
}

fn begin_attackers(game: &mut Game) {
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
}

fn attack(game: &mut Game, card: CardId) {
    begin_attackers(game);
    act(game, Action::Attack { card });
    act(game, Action::FinishAttackers);
}

fn announce(card: CardId) -> Action {
    Action::AnnounceActivate {
        card,
        ability: 0,
        counter_payment: Counters::default(),
    }
}

fn target(game: &mut Game, target: Target) {
    act(game, Action::ChooseTarget { target });
}

fn pay_if_needed(game: &mut Game) {
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
}

fn choose_cost(game: &mut Game, id: CardId) {
    let object = game.object_ref(id);
    act(game, Action::ChooseAdditionalCost { object });
}

#[test]
fn audacious_thief_draws_and_loses_life_on_the_attack_declaration() {
    let mut game = scenario(P);
    let thief = put(&mut game, P, "Audacious Thief", Zone::Battlefield);
    attack(&mut game, thief);
    settle(&mut game);
    assert_eq!(game.hand_count(P), 1);
    assert_eq!(game.state.players[P.index()].life, 19);
    assert_eq!(game.state.players[Q.index()].life, 20);
}

#[test]
fn cavalier_of_flame_discards_then_draws_buffs_the_current_team_and_counts_own_lands_on_death() {
    let mut game = scenario(P);
    let ally = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let unrelated = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    let walker = put(
        &mut game,
        Q,
        "Kaito, Cunning Infiltrator",
        Zone::Battlefield,
    );
    let own_walker = put(
        &mut game,
        P,
        "Kaito, Cunning Infiltrator",
        Zone::Battlefield,
    );
    for id in [walker, own_walker] {
        game.add_counter(id, CounterKind::Loyalty, 4);
    }
    put(&mut game, P, "Forest", Zone::Graveyard);
    put(&mut game, P, "Island", Zone::Graveyard);
    put(&mut game, Q, "Mountain", Zone::Graveyard);
    let removal = put(&mut game, P, "Murder", Zone::Hand);
    let jettison = put(&mut game, P, "Mountain", Zone::Hand);
    let cavalier = enter(&mut game, "Cavalier of Flame");
    pass_pair(&mut game);
    act(&mut game, Action::Discard { card: jettison });
    if game.legal_actions().contains(&Action::DeclineEffectPayment) {
        act(&mut game, Action::DeclineEffectPayment);
    }
    settle(&mut game);
    assert_eq!(game.object_view(jettison).zone, Zone::Graveyard);
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 1);

    act(&mut game, announce(cavalier));
    pay_if_needed(&mut game);
    settle(&mut game);
    assert_eq!(stats(&game, ally), (3, 2));
    assert!(game.keywords(ally).contains(Keywords::HASTE));
    assert_eq!(stats(&game, unrelated), (2, 2));

    cast(&mut game, removal, Some(Target::Card(cavalier)));
    settle(&mut game);
    assert_eq!(game.state.players[Q.index()].life, 17);
    assert_eq!(game.counter_count(walker, CounterKind::Loyalty), 1);
    assert_eq!(game.counter_count(own_walker, CounterKind::Loyalty), 4);
}

#[test]
fn burglar_and_aeronaut_gain_their_keyword_only_during_their_controllers_turn() {
    let mut game = scenario(P);
    let burglar = put(&mut game, P, "Blood Burglar", Zone::Battlefield);
    let aeronaut = put(&mut game, P, "Daggersail Aeronaut", Zone::Battlefield);
    assert!(game.keywords(burglar).contains(Keywords::LIFELINK));
    assert!(game.keywords(aeronaut).contains(Keywords::FLYING));
    game.state.active = Q;
    assert!(!game.keywords(burglar).contains(Keywords::LIFELINK));
    assert!(!game.keywords(aeronaut).contains(Keywords::FLYING));
    game.change_controller(game.object_ref(aeronaut), Q);
    assert!(game.keywords(aeronaut).contains(Keywords::FLYING));
}

#[test]
fn destructive_digger_sacrifices_one_artifact_or_land_and_taps_as_part_of_the_cost() {
    let mut game = scenario(P);
    let digger = put(&mut game, P, "Destructive Digger", Zone::Battlefield);
    let artifact = put(&mut game, P, "Short Bow", Zone::Battlefield);
    let land = put(&mut game, P, "Forest", Zone::Battlefield);
    let creature = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    act(&mut game, announce(digger));
    let object = game.object_ref(creature);
    reject(&mut game, Action::ChooseAdditionalCost { object });
    for victim in [artifact, land] {
        let mut branch = game.clone();
        choose_cost(&mut branch, victim);
        pay_if_needed(&mut branch);
        assert!(branch.object_view(digger).tapped);
        assert_eq!(branch.object_view(victim).zone, Zone::Graveyard);
        settle(&mut branch);
        assert_eq!(branch.hand_count(P), 1);
    }
}

#[test]
fn ember_hauler_is_sacrificed_as_a_cost_before_it_deals_two_damage() {
    let mut game = scenario(P);
    let hauler = put(&mut game, P, "Ember Hauler", Zone::Battlefield);
    let original = game.object_ref(hauler);
    act(&mut game, announce(hauler));
    target(&mut game, Target::Player(Q));
    pay_if_needed(&mut game);
    assert_eq!(game.object_view(hauler).zone, Zone::Graveyard);
    assert_eq!(game.state.players[Q.index()].life, 20);
    assert_eq!(
        game.state.stack.last().unwrap().source.unwrap().object,
        original
    );
    settle(&mut game);
    assert_eq!(game.state.players[Q.index()].life, 18);
}

#[test]
fn halberdier_has_its_printed_body_and_minotaur_can_attack_the_turn_it_enters() {
    let mut game = scenario(P);
    let soldier = enter(&mut game, "Fearless Halberdier");
    let minotaur = enter(&mut game, "Hostile Minotaur");
    assert_eq!(stats(&game, soldier), (3, 2));
    assert_eq!(stats(&game, minotaur), (3, 3));
    assert!(game.has_subtype(soldier, "Human"));
    assert!(game.has_subtype(soldier, "Warrior"));
    begin_attackers(&mut game);
    reject(&mut game, Action::Attack { card: soldier });
    act(&mut game, Action::Attack { card: minotaur });
    act(&mut game, Action::FinishAttackers);
}

#[test]
fn feral_abomination_destroys_a_blocker_whose_toughness_exceeds_its_power() {
    let mut game = scenario(P);
    let attacker = put(&mut game, P, "Feral Abomination", Zone::Battlefield);
    let blocker = put(&mut game, Q, "Gigantosaurus", Zone::Battlefield);
    assert!(stats(&game, attacker).0 < stats(&game, blocker).1);
    attack(&mut game, attacker);
    pass_pair(&mut game);
    act(&mut game, Action::Block { blocker, attacker });
    act(&mut game, Action::FinishBlockers);
    pass_pair(&mut game);
    assert_eq!(game.object_view(blocker).zone, Zone::Graveyard);
}

#[test]
fn glint_horn_buccaneer_activates_while_attacking_and_its_cost_discard_triggers_damage() {
    let mut game = scenario(P);
    let discard = put(&mut game, P, "Forest", Zone::Hand);
    let buccaneer = enter(&mut game, "Glint-Horn Buccaneer");
    assert!(game.keywords(buccaneer).contains(Keywords::HASTE));
    reject(&mut game, announce(buccaneer));
    attack(&mut game, buccaneer);
    act(&mut game, announce(buccaneer));
    choose_cost(&mut game, discard);
    pay_if_needed(&mut game);
    assert_eq!(game.object_view(discard).zone, Zone::Graveyard);
    pass_pair(&mut game);
    assert_eq!(game.state.players[Q.index()].life, 19);
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 0);
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 1);
}

#[test]
fn goblin_bird_grabber_needs_a_flying_creature_of_its_own_controller() {
    let mut game = scenario(P);
    let goblin = put(&mut game, P, "Goblin Bird-Grabber", Zone::Battlefield);
    put(&mut game, Q, "Healer's Hawk", Zone::Battlefield);
    reject(&mut game, announce(goblin));
    put(&mut game, P, "Healer's Hawk", Zone::Battlefield);
    act(&mut game, announce(goblin));
    pay_if_needed(&mut game);
    settle(&mut game);
    assert!(game.keywords(goblin).contains(Keywords::FLYING));
    game.finish_cleanup();
    assert!(!game.keywords(goblin).contains(Keywords::FLYING));
}

#[test]
fn goblin_ringleader_puts_all_goblins_into_hand_and_manually_orders_the_rest() {
    let mut game = scenario(P);
    let non_goblins = ["Forest", "Shock"].map(|name| put(&mut game, P, name, Zone::Library));
    let goblins =
        ["Goblin Piker", "Goblin Smuggler"].map(|name| put(&mut game, P, name, Zone::Library));
    let leader = enter(&mut game, "Goblin Ringleader");
    assert!(game.keywords(leader).contains(Keywords::HASTE));
    pass_pair(&mut game);
    for id in goblins {
        if game
            .legal_actions()
            .contains(&Action::SelectLibrary { card: id })
        {
            act(&mut game, Action::SelectLibrary { card: id });
        }
    }
    if game
        .legal_actions()
        .contains(&Action::FinishLibrarySelection)
    {
        act(&mut game, Action::FinishLibrarySelection);
    }
    for &id in non_goblins.iter().rev() {
        act(&mut game, Action::OrderLibraryBottom { card: id });
    }
    settle(&mut game);
    for id in goblins {
        assert_eq!(game.object_view(id).zone, Zone::Hand);
        assert!(game.observe(Q).known_hand.contains(&game.object_ref(id)));
    }
    assert_eq!(&game.state.players[P.index()].library[..2], &non_goblins,);
}

#[test]
fn immortal_phoenix_returns_to_its_owner_even_if_it_dies_under_other_control() {
    for name in ["Immortal Phoenix", "Mortus Strider"] {
        let mut game = scenario(Q);
        let phoenix = put(&mut game, P, name, Zone::Battlefield);
        assert_eq!(
            game.keywords(phoenix).contains(Keywords::FLYING),
            name == "Immortal Phoenix"
        );
        game.change_controller(game.object_ref(phoenix), Q);
        let removal = put(&mut game, Q, "Murder", Zone::Hand);
        cast(&mut game, removal, Some(Target::Card(phoenix)));
        pass_pair(&mut game);
        let trigger = game.state.stack.last().unwrap();
        assert_eq!(
            trigger.return_link.as_ref().unwrap().object,
            game.object_ref(phoenix)
        );
        settle(&mut game);
        let returned = game.object_view(phoenix);
        assert_eq!(returned.zone, Zone::Hand);
        assert_eq!(returned.owner, P);
        assert!(
            game.observe(P)
                .objects
                .iter()
                .any(|object| object.id == phoenix)
        );
    }
}

#[test]
fn keldon_raider_draws_only_if_its_controller_discards() {
    let mut game = scenario(P);
    let card = put(&mut game, P, "Forest", Zone::Hand);
    enter(&mut game, "Keldon Raider");
    pass_pair(&mut game);
    let mut declined = game.clone();
    act(&mut declined, Action::DeclineEffectPayment);
    assert_eq!(declined.state.players[P.index()].cards_drawn_this_turn, 0);
    act(&mut game, Action::Discard { card });
    settle(&mut game);
    assert_eq!(game.object_view(card).zone, Zone::Graveyard);
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 1);
}

#[test]
fn lavakin_brawler_counts_elementals_controlled_when_its_attack_trigger_resolves() {
    let mut game = scenario(P);
    let brawler = put(&mut game, P, "Lavakin Brawler", Zone::Battlefield);
    let own = put(&mut game, P, "Brushfire Elemental", Zone::Battlefield);
    put(&mut game, Q, "Brushfire Elemental", Zone::Battlefield);
    put(&mut game, P, "Bear Cub", Zone::Battlefield);
    attack(&mut game, brawler);
    let mut fewer = game.clone();
    fewer.move_object(own, Zone::Exile);
    settle(&mut fewer);
    settle(&mut game);
    assert_eq!(stats(&fewer, brawler), (3, 4));
    assert_eq!(stats(&game, brawler), (4, 4));
}

#[test]
fn pack_mastiff_boosts_only_its_controllers_matching_creatures() {
    let mut game = scenario(P);
    let source = put(&mut game, P, "Pack Mastiff", Zone::Battlefield);
    let ally = put(&mut game, P, "Pack Mastiff", Zone::Battlefield);
    let opposing = put(&mut game, Q, "Pack Mastiff", Zone::Battlefield);
    let unrelated = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    act(&mut game, announce(source));
    pay_if_needed(&mut game);
    settle(&mut game);
    for (id, bonus) in [(source, 1), (ally, 1), (opposing, 0), (unrelated, 0)] {
        assert_eq!(stats(&game, id), (2 + bonus, 2));
    }
}

#[test]
fn pyroclastic_elemental_targets_players_including_its_controller() {
    let mut game = scenario(P);
    let source = put(&mut game, P, "Pyroclastic Elemental", Zone::Battlefield);
    let foe = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    act(&mut game, announce(source));
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(foe),
        },
    );
    target(&mut game, Target::Player(P));
    pay_if_needed(&mut game);
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].life, 19);
    assert_eq!(game.state.players[Q.index()].life, 20);
}

#[test]
fn ripscale_predator_fails_to_accept_one_blocker_and_accepts_two() {
    let mut game = scenario(P);
    let predator = put(&mut game, P, "Ripscale Predator", Zone::Battlefield);
    let first = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    let second = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    attack(&mut game, predator);
    pass_pair(&mut game);
    let block = |blocker| Action::Block {
        blocker,
        attacker: predator,
    };
    let mut alone = game.clone();
    alone.move_object(second, Zone::Exile);
    reject(&mut alone, block(first));
    act(&mut game, block(first));
    reject(&mut game, Action::FinishBlockers);
    act(&mut game, block(second));
    act(&mut game, Action::FinishBlockers);
}

#[test]
fn rotting_regisaur_requires_a_discard_at_its_controllers_upkeep() {
    let mut game = scenario(P);
    let source = put(&mut game, P, "Rotting Regisaur", Zone::Battlefield);
    let discard = put(&mut game, P, "Forest", Zone::Hand);
    assert_eq!(stats(&game, source), (7, 6));
    game.begin_step(Step::Upkeep);
    game.prepare_triggers();
    pass_pair(&mut game);
    reject(&mut game, Action::DeclineEffectPayment);
    act(&mut game, Action::Discard { card: discard });
    settle(&mut game);
    assert_eq!(game.object_view(discard).zone, Zone::Graveyard);
}

#[test]
fn rubblebelt_recluse_must_attack_if_able() {
    let mut game = scenario(P);
    let must_attack = put(&mut game, P, "Rubblebelt Recluse", Zone::Battlefield);
    begin_attackers(&mut game);
    let mut tapped = game.clone();
    tapped.state.objects[must_attack as usize].tapped = true;
    act(&mut tapped, Action::FinishAttackers);
    reject(&mut game, Action::FinishAttackers);
    act(&mut game, Action::Attack { card: must_attack });
    act(&mut game, Action::FinishAttackers);
}

#[test]
fn sanitarium_skeleton_returns_only_the_paid_source_from_its_graveyard() {
    let mut game = scenario(Q);
    let first = put(&mut game, P, "Sanitarium Skeleton", Zone::Graveyard);
    let second = put(&mut game, P, "Sanitarium Skeleton", Zone::Graveyard);
    act(&mut game, Action::Pass);
    act(&mut game, announce(first));
    pay_if_needed(&mut game);
    assert!(game.state.stack.last().unwrap().targets.is_empty());
    settle(&mut game);
    assert_eq!(game.object_view(first).zone, Zone::Hand);
    assert_eq!(game.object_view(second).zone, Zone::Graveyard);
}

#[test]
fn scorch_spitter_damages_a_player_or_planeswalker_and_not_a_battle() {
    let mut start = scenario(P);
    let spitter = put(&mut start, P, "Scorch Spitter", Zone::Battlefield);
    let walker = put(
        &mut start,
        Q,
        "Kaito, Cunning Infiltrator",
        Zone::Battlefield,
    );
    let battle = put(&mut start, P, "@fixture/siege-front", Zone::Battlefield);
    start.add_counter(walker, CounterKind::Loyalty, 4);
    start.add_counter(battle, CounterKind::Defense, 5);
    let walker_ref = start.object_ref(walker);
    let battle_ref = start.object_ref(battle);
    start.set_battle_protector(battle_ref, Q);
    for (action, life, loyalty) in [
        (Action::Attack { card: spitter }, 19, 4),
        (
            Action::AttackPlaneswalker {
                card: spitter,
                defender: walker_ref,
            },
            20,
            3,
        ),
        (
            Action::AttackBattle {
                card: spitter,
                defender: battle_ref,
            },
            20,
            4,
        ),
    ] {
        let mut game = start.clone();
        begin_attackers(&mut game);
        act(&mut game, action);
        act(&mut game, Action::FinishAttackers);
        assert!(game.state.stack.last().unwrap().targets.is_empty());
        settle(&mut game);
        assert_eq!(game.state.players[Q.index()].life, life);
        assert_eq!(game.counter_count(walker, CounterKind::Loyalty), loyalty);
        assert_eq!(game.counter_count(battle, CounterKind::Defense), 5);
    }
}
