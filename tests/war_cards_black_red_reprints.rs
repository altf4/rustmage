//! WAR reprints exercise the existing canonical card definitions.
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn play_card(game: &mut Game, name: &str) -> CardId {
    let card = put(game, P, name, Zone::Hand);
    cast(game, card, None);
    settle(game);
    card
}

fn activate(game: &mut Game, card: CardId, ability: u16) {
    act(
        game,
        Action::AnnounceActivate {
            card,
            ability,
            counter_payment: Counters::default(),
        },
    );
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
}

#[test]
fn bolt_bend_uses_ferocious_to_redirect_an_exact_single_target_spell() {
    let mut game = scenario(P);
    let creature = put(&mut game, P, "Shivan Dragon", Zone::Battlefield);
    let bend = put(&mut game, P, "Bolt Bend", Zone::Hand);
    let shock = put(&mut game, Q, "Shock", Zone::Hand);
    game.state.players[0].mana = [0, 0, 0, 1, 0, 0];
    act(&mut game, Action::Pass);
    cast(&mut game, shock, Some(Target::Player(P)));
    act(&mut game, Action::Pass);
    let original = game.state.stack.last().unwrap().id;
    let action = Action::AnnounceCast { card: bend };
    let mut weaker = game.clone();
    weaker.move_object(creature, Zone::Exile);
    reject(&mut weaker, action);
    cast(&mut game, bend, Some(Target::Stack(original)));
    pass_pair(&mut game);
    act(
        &mut game,
        Action::SetStackTarget {
            index: 0,
            target: Target::Player(Q),
        },
    );
    if game.legal_actions().contains(&Action::FinishStackTargets) {
        act(&mut game, Action::FinishStackTargets);
    }
    settle(&mut game);
    assert_eq!(
        (game.state.players[0].life, game.state.players[1].life),
        (20, 18)
    );
}

#[test]
fn goblin_assailant_reuses_the_same_two_two_goblin_warrior() {
    let mut game = scenario(P);
    let assailant = play_card(&mut game, "Goblin Assailant");
    let view = game.object_view(assailant);
    assert_eq!(view.card, Card::from_catalogue_id(10744));
    assert_eq!(stats(&game, assailant), (2, 2));
    assert!(view.has_subtype("Goblin") && view.has_subtype("Warrior"));
    assert_eq!(game.keywords(assailant), Keywords::NONE);
}

#[test]
fn liliana_reuses_its_zombie_factory_death_draw_and_permanent_type_choices() {
    let mut game = scenario(P);
    let liliana = play_card(&mut game, "Liliana, Dreadhorde General");
    assert_eq!(game.counter_count(liliana, CounterKind::Loyalty), 6);
    let mut ultimate = game.clone();
    activate(&mut game, liliana, 0);
    settle(&mut game);
    let token = game.controlled_token_ids(P).next().unwrap();
    assert!(game.has_subtype(token, "Zombie"));
    assert_eq!(stats(&game, token), (2, 2));
    game.move_object(token, Zone::Graveyard);
    game.prepare_triggers();
    settle(&mut game);
    assert_eq!(game.state.players[0].cards_drawn_this_turn, 1);

    let kept_creature = put(&mut ultimate, Q, "Bear Cub", Zone::Battlefield);
    let lost_creature = put(&mut ultimate, Q, "Hill Giant", Zone::Battlefield);
    let kept_land = put(&mut ultimate, Q, "Forest", Zone::Battlefield);
    let lost_land = put(&mut ultimate, Q, "Island", Zone::Battlefield);
    ultimate.add_counter(liliana, CounterKind::Loyalty, 3);
    activate(&mut ultimate, liliana, 2);
    pass_pair(&mut ultimate);
    for _ in 0..2 {
        let next = ultimate.legal_actions().into_iter().find(|action| {
            matches!(action, Action::KeepPermanentType { object } if object.card == kept_creature || object.card == kept_land)
        }).unwrap();
        act(&mut ultimate, next);
    }
    settle(&mut ultimate);
    for id in [kept_creature, kept_land] {
        assert_eq!(ultimate.object_view(id).zone, Zone::Battlefield);
    }
    for id in [lost_creature, lost_land] {
        assert_eq!(ultimate.object_view(id).zone, Zone::Graveyard);
    }
}

#[test]
fn sorins_thirst_gains_two_even_when_a_shield_prevents_its_damage() {
    let mut game = scenario(P);
    let creature = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    game.add_counter(creature, CounterKind::Shield, 1);
    let spell = put(&mut game, P, "Sorin's Thirst", Zone::Hand);
    cast(&mut game, spell, Some(Target::Card(creature)));
    settle(&mut game);
    assert_eq!(game.object_view(creature).zone, Zone::Battlefield);
    assert_eq!(game.counter_count(creature, CounterKind::Shield), 0);
    assert_eq!(game.state.players[0].life, 22);
}

#[test]
fn spellgorger_weird_only_grows_from_a_noncreature_cast() {
    let mut game = scenario(P);
    let weird = play_card(&mut game, "Spellgorger Weird");
    play_card(&mut game, "Bear Cub");
    assert_eq!(stats(&game, weird), (2, 2));
    let shock = put(&mut game, P, "Shock", Zone::Hand);
    cast(&mut game, shock, Some(Target::Player(Q)));
    settle(&mut game);
    assert_eq!(stats(&game, weird), (3, 3));
}

#[test]
fn turret_ogre_checks_another_creatures_power_and_has_reach() {
    let mut game = scenario(P);
    let lone = play_card(&mut game, "Turret Ogre");
    assert!(game.keywords(lone).contains(Keywords::REACH));
    assert_eq!(game.state.players[1].life, 20);
    play_card(&mut game, "Turret Ogre");
    assert_eq!(game.state.players[1].life, 18);
}

#[test]
fn unlikely_aid_temporary_indestructibility_survives_lethal_damage() {
    let mut game = scenario(P);
    let creature = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let aid = put(&mut game, P, "Unlikely Aid", Zone::Hand);
    cast(&mut game, aid, Some(Target::Card(creature)));
    settle(&mut game);
    assert_eq!(stats(&game, creature), (4, 2));
    let shock = put(&mut game, Q, "Shock", Zone::Hand);
    act(&mut game, Action::Pass);
    cast(&mut game, shock, Some(Target::Card(creature)));
    settle(&mut game);
    assert_eq!(game.object_view(creature).zone, Zone::Battlefield);
    assert_eq!(game.object_view(creature).damage, 2);
}

#[test]
fn vampire_opportunist_loses_and_gains_two_without_targeting() {
    let mut game = scenario(P);
    let vampire = play_card(&mut game, "Vampire Opportunist");
    activate(&mut game, vampire, 0);
    assert!(game.state.stack.last().unwrap().targets.is_empty());
    settle(&mut game);
    assert_eq!(
        (game.state.players[0].life, game.state.players[1].life),
        (22, 18)
    );
}
