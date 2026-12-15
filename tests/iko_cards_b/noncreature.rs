use crate::flows::{advance, announce_activation, apply_raw_and_index, resolve};
use crate::{cast_named, passes, play, support::*};
use rustmage_core::{cards::*, engine::*};

#[test]
fn gremlin_and_pyroceratops_trigger_above_noncreature_spells_even_when_countered() {
    let p = Player::P0;
    let mut g = scenario(p);
    let gremlin = put(&mut g, p, "Blisterspit Gremlin", Zone::Battlefield);
    let dinosaur = play(&mut g, "Pyroceratops", None);
    assert_eq!(stats(&g, gremlin), (1, 1));
    assert_eq!(stats(&g, dinosaur), (2, 3));
    assert!(g.keywords(dinosaur).contains(Keywords::TRAMPLE));
    g.state.players[0].mana = [0, 0, 0, 1, 0, 1];
    announce_activation(&mut g, gremlin, 0);
    pay(&mut g);
    assert!(g.object_view(gremlin).tapped);
    assert_eq!(g.state.players[0].mana, [0, 0, 0, 1, 0, 0]);
    settle(&mut g);
    assert_eq!(g.state.players[1].life, 19);
    let mut creature = g.clone();
    play(&mut creature, "Blisterspit Gremlin", None);
    assert!(creature.object_view(gremlin).tapped);
    assert_eq!(creature.counter_count(dinosaur, CounterKind::PlusOne), 0);

    let noncreature = cast_named(&mut g, "Blazing Volley", None);
    advance(&mut g, |g| {
        g.state.pending == Pending::Priority && g.state.stack.len() == 3
    });
    let mut stale = g.clone();
    stale.move_object(dinosaur, Zone::Exile);
    stale.move_object(dinosaur, Zone::Battlefield);
    resolve(&mut stale);
    assert!(stale.object_view(dinosaur).counters.is_empty());
    if g.actor() == Some(p) {
        act(&mut g, Action::Pass);
    }
    cast_named(&mut g, "Counterspell", Some(Target::Spell(noncreature)));
    resolve(&mut g);
    assert_eq!(g.object_view(noncreature).zone, Zone::Graveyard);
    assert!(!g.object_view(gremlin).tapped);
    assert_eq!(g.counter_count(dinosaur, CounterKind::PlusOne), 1);
}

#[test]
fn an_uncast_spell_copy_does_not_trigger_pyroceratops_twice() {
    let p = Player::P0;
    let mut g = scenario(p);
    put(&mut g, p, "Double Vision", Zone::Battlefield);
    let dinosaur = put(&mut g, p, "Pyroceratops", Zone::Battlefield);
    let enemy = put(&mut g, p.other(), "Gloom Pangolin", Zone::Battlefield);
    play(&mut g, "Blazing Volley", None);
    assert_eq!(g.object_view(enemy).damage, 2);
    assert_eq!(g.counter_count(dinosaur, CounterKind::PlusOne), 1);
}

#[test]
fn cathartic_reunion_pays_with_two_distinct_other_cards_even_if_countered() {
    let p = Player::P0;
    let mut g = scenario(p);
    let spell = put(&mut g, p, "Cathartic Reunion", Zone::Hand);
    let first = put(&mut g, p, "Drannith Stinger", Zone::Hand);
    let opponent = put(&mut g, p.other(), "Forest", Zone::Hand);
    reject(&mut g, Action::AnnounceCast { card: spell });
    let second = put(&mut g, p, "Forest", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card: spell });
    let object = g.object_ref(first);
    apply_raw_and_index(&mut g, Action::ChooseAdditionalCost { object });
    for invalid in [first, spell, opponent] {
        let object = g.object_ref(invalid);
        reject(&mut g, Action::ChooseAdditionalCost { object });
    }
    assert_eq!(g.object_view(first).zone, Zone::Hand);
    let object = g.object_ref(second);
    apply_raw_and_index(&mut g, Action::ChooseAdditionalCost { object });
    pay(&mut g);
    assert!(g.observe(p.other()).cycling_history.is_empty());
    assert_eq!(g.state.players[0].cards_discarded_this_turn, 2);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 0);
    let mut countered = g.clone();
    act(&mut countered, Action::Pass);
    cast_named(&mut countered, "Counterspell", Some(Target::Spell(spell)));
    resolve(&mut countered);
    for id in [first, second, spell] {
        assert_eq!(countered.object_view(id).zone, Zone::Graveyard);
    }
    assert_eq!(countered.state.players[0].cards_drawn_this_turn, 0);
    settle(&mut g);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 3);
    assert_eq!(g.hand_count(p), 3);
}

#[test]
fn fire_prophecy_draws_only_after_a_private_bottom_choice_with_a_live_target() {
    let p = Player::P1;
    let mut g = scenario(p);
    let victim = put(&mut g, p.other(), "Gloom Pangolin", Zone::Battlefield);
    let top = put(&mut g, p, "Island", Zone::Library);
    let foreign = put(&mut g, p.other(), "Shock", Zone::Hand);
    let mut empty = g.clone();
    cast_named(&mut empty, "Fire Prophecy", Some(Target::Card(victim)));
    passes(&mut empty);
    act(&mut empty, Action::DeclineEffectPayment);
    settle(&mut empty);
    assert_eq!(empty.hand_count(p), 0);
    let card = put(&mut g, p, "Grizzly Bears", Zone::Hand);
    cast_named(&mut g, "Fire Prophecy", Some(Target::Card(victim)));
    let mut stale = g.clone();
    stale.move_object(victim, Zone::Exile);
    settle(&mut stale);
    assert_eq!(stale.object_view(card).zone, Zone::Hand);
    assert_eq!(stale.top_library_card(p), Some(top));
    passes(&mut g);
    assert_eq!(g.object_view(victim).damage, 3);
    assert!(g.observe(p.other()).effect_choice.is_none());
    let object = g.object_ref(foreign);
    reject(&mut g, Action::BottomHandCard { object });
    let mut declined = g.clone();
    act(&mut declined, Action::DeclineEffectPayment);
    settle(&mut declined);
    assert_eq!(declined.object_view(card).zone, Zone::Hand);
    assert_eq!(declined.state.players[1].cards_drawn_this_turn, 0);
    let object = g.object_ref(card);
    apply_raw_and_index(&mut g, Action::BottomHandCard { object });
    settle(&mut g);
    assert_eq!(g.state.players[1].library[0], card);
    assert_eq!(g.object_view(top).zone, Zone::Hand);
    assert_eq!(g.state.players[1].cards_drawn_this_turn, 1);
    assert!(
        g.observe(p.other())
            .objects
            .iter()
            .all(|o| o.id != card && o.id != top)
    );
}
