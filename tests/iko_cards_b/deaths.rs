use crate::flows::{
    advance, announce_activation, apply_raw_and_index, attack, choose_targets, resolve, tokens,
};
use crate::{cast_named, passes, play, support::*};
use rustmage_core::{cards::*, engine::*};

const SOLDIER: Card = Card::from_catalogue_id(5241);
const DINOSAUR: Card = Card::from_catalogue_id(10087);

#[test]
fn bastion_drains_once_for_each_friendly_death_in_a_sweep_including_its_own_token() {
    let p = Player::P1;
    let mut g = scenario(p);
    let bastion = play(&mut g, "Bastion of Remembrance", None);
    let soldiers = tokens(&g, p, SOLDIER);
    assert_eq!(soldiers.len(), 1);
    let view = g.object_view(soldiers[0]);
    assert_eq!(stats(&g, soldiers[0]), (1, 1));
    assert_eq!(view.colors, 1);
    assert!(view.is_token() && view.has_subtype("Human") && view.has_subtype("Soldier"));
    let ally = put(&mut g, p, "Frenzied Raptor", Zone::Battlefield);
    let enemy = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    put(&mut g, p, "Fiery Emancipation", Zone::Battlefield);
    play(&mut g, "Day of Judgment", None);
    assert!(tokens(&g, p, SOLDIER).is_empty());
    for creature in [ally, enemy] {
        assert_eq!(g.object_view(creature).zone, Zone::Graveyard);
    }
    assert_eq!(g.object_view(bastion).zone, Zone::Battlefield);
    assert_eq!((g.state.players[1].life, g.state.players[0].life), (22, 18));
}

#[test]
fn serrated_scorpion_deals_damage_after_death_and_gains_a_fixed_two_life() {
    let p = Player::P0;
    let mut g = scenario(p);
    let scorpion = play(&mut g, "Serrated Scorpion", None);
    assert_eq!(stats(&g, scorpion), (1, 2));
    let mut exiled = g.clone();
    exiled.move_object(scorpion, Zone::Exile);
    resolve(&mut exiled);
    assert_eq!(
        (exiled.state.players[0].life, exiled.state.players[1].life),
        (20, 20)
    );
    put(&mut g, p, "Fiery Emancipation", Zone::Battlefield);
    cast_named(&mut g, "Murder", Some(Target::Card(scorpion)));
    passes(&mut g);
    assert_eq!(g.object_view(scorpion).zone, Zone::Graveyard);
    assert_eq!(g.state.players[1].life, 20);
    resolve(&mut g);
    assert_eq!((g.state.players[0].life, g.state.players[1].life), (22, 14));
}

#[test]
fn forbidden_friendship_creates_both_tokens_together_but_only_the_dinosaur_has_haste() {
    let p = Player::P0;
    let mut g = scenario(p);
    put(&mut g, p, "Impact Tremors", Zone::Battlefield);
    let mut doubled = g.clone();
    put(&mut doubled, p, "Doubling Season", Zone::Battlefield);
    play(&mut doubled, "Forbidden Friendship", None);
    assert_eq!(tokens(&doubled, p, DINOSAUR).len(), 2);
    assert_eq!(tokens(&doubled, p, SOLDIER).len(), 2);
    assert_eq!(doubled.state.players[1].life, 16);

    play(&mut g, "Forbidden Friendship", None);
    let dinosaur = tokens(&g, p, DINOSAUR)[0];
    let human = tokens(&g, p, SOLDIER)[0];
    assert_eq!(g.state.players[1].life, 18);
    assert_eq!(g.object_view(dinosaur).colors, 8);
    assert_eq!(g.object_view(human).colors, 1);
    assert!(g.object_view(dinosaur).has_subtype("Dinosaur"));
    assert!(
        g.object_view(human).has_subtype("Human") && g.object_view(human).has_subtype("Soldier")
    );
    assert_eq!(stats(&g, dinosaur), (1, 1));
    assert_eq!(stats(&g, human), (1, 1));
    advance(&mut g, |g| g.state.pending == Pending::Attackers);
    reject(&mut g, Action::Attack { card: human });
    attack(&mut g, dinosaur);
    advance(&mut g, |g| g.state.step == Step::Main2);
    assert_eq!(g.state.players[1].life, 17);
}

#[test]
fn nightsquad_commando_requires_an_actual_attack_but_the_attacker_can_be_gone() {
    let p = Player::P0;
    let mut g = scenario(p);
    let early = play(&mut g, "Nightsquad Commando", None);
    assert_eq!(stats(&g, early), (2, 3));
    assert!(tokens(&g, p, SOLDIER).is_empty());
    let mut quiet = g.clone();
    quiet.state.step = Step::Main2;
    play(&mut quiet, "Nightsquad Commando", None);
    assert!(tokens(&quiet, p, SOLDIER).is_empty());
    let attacker = put(&mut g, p, "Frenzied Raptor", Zone::Battlefield);
    attack(&mut g, attacker);
    g.state.players[0].mana = [0, 0, 0, 1, 0, 0];
    play(&mut g, "Shock", Some(Target::Card(attacker)));
    assert_eq!(g.object_view(attacker).zone, Zone::Graveyard);
    advance(&mut g, |g| g.state.step == Step::Main2);
    g.state.players[0].mana = [0, 0, 1, 0, 0, 2];
    play(&mut g, "Nightsquad Commando", None);
    assert_eq!(tokens(&g, p, SOLDIER).len(), 1);
}

fn sacrifice(g: &mut Game, card: CardId) {
    let object = g.object_ref(card);
    apply_raw_and_index(g, Action::ChooseAdditionalCost { object });
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(g);
    }
    assert_eq!(g.object_view(card).zone, Zone::Graveyard);
}

#[test]
fn bushmeat_poacher_samples_another_creatures_toughness_when_paying_the_activation() {
    let p = Player::P1;
    let mut g = scenario(p);
    let poacher = put(&mut g, p, "Bushmeat Poacher", Zone::Battlefield);
    assert_eq!(stats(&g, poacher), (2, 4));
    let other = put(&mut g, p, "Gloom Pangolin", Zone::Battlefield);
    let enemy = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    g.add_counter(other, CounterKind::PlusOne, 2);
    g.state.players[1].mana = [0, 0, 0, 0, 0, 1];
    announce_activation(&mut g, poacher, 0);
    for card in [poacher, enemy] {
        let object = g.object_ref(card);
        reject(&mut g, Action::ChooseAdditionalCost { object });
    }
    sacrifice(&mut g, other);
    assert!(g.object_view(poacher).tapped);
    assert_eq!(g.state.players[1].mana, [0; 6]);
    assert_eq!(g.state.players[1].life, 20);
    assert_eq!(g.state.players[1].cards_drawn_this_turn, 0);
    g.move_object(poacher, Zone::Exile);
    g.move_object(other, Zone::Battlefield);
    resolve(&mut g);
    assert_eq!(g.state.players[1].life, 27);
    assert_eq!(g.state.players[1].cards_drawn_this_turn, 1);
}

#[test]
fn weaponize_can_sacrifice_its_target_or_pay_repeatedly_for_player_and_creature_damage() {
    let p = Player::P1;
    let mut g = scenario(p);
    let source = play(&mut g, "Weaponize the Monsters", None);
    let first = put(&mut g, p, "Frenzied Raptor", Zone::Battlefield);
    let second = put(&mut g, p, "Gloom Pangolin", Zone::Battlefield);
    let enemy = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    g.state.players[1].mana = [0, 0, 0, 0, 0, 4];
    let mut same = g.clone();
    announce_activation(&mut same, source, 0);
    choose_targets(&mut same, &[Target::Card(first)]);
    sacrifice(&mut same, first);
    settle(&mut same);
    assert_eq!(same.state.players[1].mana, [0, 0, 0, 0, 0, 2]);
    assert_eq!(same.state.players[0].life, 20);
    for (victim, target) in [
        (first, Target::Player(p.other())),
        (second, Target::Card(enemy)),
    ] {
        announce_activation(&mut g, source, 0);
        choose_targets(&mut g, &[target]);
        let object = g.object_ref(enemy);
        reject(&mut g, Action::ChooseAdditionalCost { object });
        sacrifice(&mut g, victim);
        assert!(!g.object_view(source).tapped);
        settle(&mut g);
    }
    assert_eq!(g.state.players[1].mana, [0; 6]);
    assert_eq!(g.state.players[0].life, 18);
    assert_eq!(g.object_view(enemy).zone, Zone::Graveyard);
}
