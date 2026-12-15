use super::*;

#[test]
fn slitherwisp_needs_an_actual_flash_spell_and_can_trigger_on_the_opponents_turn() {
    let p = Player::P1;
    let mut g = scenario(p);
    g.state.active = p.other();
    g.state.step = Step::End;
    let wisp = put(&mut g, p, "Slitherwisp", Zone::Hand);
    cast(&mut g, wisp, None);
    settle(&mut g);
    assert_eq!(g.hand_count(p), 0);
    assert_eq!(g.state.players[p.other().index()].life, 20);
    let foe = put(&mut g, p.other(), "Spectral Sailor", Zone::Hand);
    cast(&mut g, foe, None);
    assert_eq!(g.state.stack.len(), 1);
    settle(&mut g);
    act(&mut g, Action::Pass);
    let mut as_if = g.clone();
    let scrutiny = put(&mut as_if, p, "Silver Scrutiny", Zone::Hand);
    act(&mut as_if, Action::AnnounceCast { card: scrutiny });
    act(&mut as_if, Action::ChooseX { value: 1 });
    pay(&mut as_if);
    assert_eq!(as_if.state.stack.len(), 1);
    settle(&mut as_if);
    assert_eq!(as_if.hand_count(p), 1);
    assert_eq!(as_if.state.players[p.other().index()].life, 20);
    let instant = put(&mut g, p, "Shock", Zone::Hand);
    cast(&mut g, instant, Some(Target::Player(p.other())));
    assert_eq!(g.state.stack.len(), 1);
    let another = put(&mut g, p, "Spectral Sailor", Zone::Hand);
    cast(&mut g, another, None);
    assert_eq!(g.state.stack.len(), 3);
    resolve(&mut g);
    assert_eq!(g.object_view(another).zone, Zone::Stack);
    assert_eq!(g.hand_count(p), 1);
    assert_eq!(g.state.players[p.other().index()].life, 19);
    settle(&mut g);
    assert_eq!(g.state.players[p.other().index()].life, 17);
}

#[test]
fn sprite_and_whirlwind_reward_noncreature_casts_before_resolution_even_when_countered() {
    let p = Player::P0;
    let mut g = scenario(p);
    let dragon = put(&mut g, p, "Sprite Dragon", Zone::Hand);
    cast(&mut g, dragon, None);
    settle(&mut g);
    assert!(g.keywords(dragon).contains(Keywords::FLYING));
    let mut attack_now = g.clone();
    attack(&mut attack_now, &[dragon]);
    resolve(&mut attack_now);
    act(&mut attack_now, Action::FinishBlockers);
    resolve(&mut attack_now);
    assert_eq!(attack_now.state.players[p.other().index()].life, 19);
    put(&mut g, p, "Whirlwind of Thought", Zone::Battlefield);
    let creature = put(&mut g, p, "Bear Cub", Zone::Hand);
    cast(&mut g, creature, None);
    assert_eq!(g.state.stack.len(), 1);
    settle(&mut g);
    let artifact = put(&mut g, p, "Short Bow", Zone::Hand);
    cast(&mut g, artifact, None);
    triggers(&mut g);
    assert_eq!(g.state.stack.len(), 3);
    let counter = put(&mut g, p.other(), "Negate", Zone::Hand);
    act(&mut g, Action::Pass);
    cast(&mut g, counter, Some(Target::Spell(artifact)));
    assert_eq!(g.state.stack.len(), 4);
    settle(&mut g);
    assert_eq!(g.object_view(artifact).zone, Zone::Graveyard);
    assert_eq!(stats(&g, dragon), (2, 2));
    assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 1);
    let instant = put(&mut g, p, "Shock", Zone::Hand);
    cast(&mut g, instant, Some(Target::Player(p.other())));
    triggers(&mut g);
    resolve(&mut g);
    resolve(&mut g);
    assert_eq!(g.object_view(instant).zone, Zone::Stack);
    assert_eq!(g.counter_count(dragon, CounterKind::PlusOne), 2);
    assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 2);
    settle(&mut g);
}

#[test]
fn copying_a_spell_does_not_repeat_noncreature_cast_triggers() {
    let p = Player::P1;
    let mut g = scenario(p);
    let twice = put(&mut g, p, "Galvanic Iteration", Zone::Hand);
    cast(&mut g, twice, None);
    settle(&mut g);
    let source = put(&mut g, p, "Sprite Dragon", Zone::Battlefield);
    put(&mut g, p, "Whirlwind of Thought", Zone::Battlefield);
    let draw = put(&mut g, p, "Divination", Zone::Hand);
    cast(&mut g, draw, None);
    triggers(&mut g);
    settle(&mut g);
    assert_eq!(g.counter_count(source, CounterKind::PlusOne), 1);
    assert_eq!(g.hand_count(p), 5);
}

#[test]
fn song_extends_land_plays_rewards_all_own_spells_and_discards_on_its_controllers_end_step() {
    let p = Player::P0;
    let mut g = scenario(p);
    let first = put(&mut g, p, "Island", Zone::Hand);
    let second = put(&mut g, p, "Plains", Zone::Hand);
    let third = put(&mut g, p, "Forest", Zone::Hand);
    act(&mut g, Action::PlayLand { card: first });
    reject(&mut g, Action::PlayLand { card: second });
    let song = put(&mut g, p, "Song of Creation", Zone::Hand);
    cast(&mut g, song, None);
    settle(&mut g);
    act(&mut g, Action::PlayLand { card: second });
    reject(&mut g, Action::PlayLand { card: third });
    assert_eq!(g.hand_count(p), 1);
    let bear = put(&mut g, p, "Bear Cub", Zone::Hand);
    cast(&mut g, bear, None);
    let counter = put(&mut g, p.other(), "Counterspell", Zone::Hand);
    act(&mut g, Action::Pass);
    cast(&mut g, counter, Some(Target::Spell(bear)));
    assert_eq!(g.state.stack.len(), 3);
    settle(&mut g);
    assert_eq!(g.object_view(bear).zone, Zone::Graveyard);
    assert_eq!(g.hand_count(p), 3);
    let artifact = put(&mut g, p, "Short Bow", Zone::Hand);
    cast(&mut g, artifact, None);
    settle(&mut g);
    assert_eq!(g.hand_count(p), 5);
    let mut away = g.clone();
    away.state.active = p.other();
    step(&mut away, Step::End);
    assert!(away.state.stack.is_empty());
    step(&mut g, Step::End);
    resolve(&mut g);
    for _ in 0..5 {
        choose(&mut g, |a| matches!(a, Action::Discard { .. }));
    }
    settle(&mut g);
    assert_eq!(g.hand_count(p), 0);
    assert_eq!(g.state.players[p.index()].cards_discarded_this_turn, 5);
}

#[test]
fn rielle_counts_live_spells_but_remembers_the_first_discard_even_across_reentry() {
    let p = Player::P0;
    for present in [true, false] {
        let mut g = scenario(p);
        put(&mut g, p, "Song of Creation", Zone::Battlefield);
        let rielle = put(
            &mut g,
            p,
            "Rielle, the Everwise",
            if present {
                Zone::Battlefield
            } else {
                Zone::Exile
            },
        );
        let a = put(&mut g, p, "Shock", Zone::Hand);
        let b = put(&mut g, p, "Divination", Zone::Hand);
        put(&mut g, p.other(), "Shock", Zone::Graveyard);
        put(&mut g, p, "Bear Cub", Zone::Graveyard);
        step(&mut g, Step::End);
        resolve(&mut g);
        act(&mut g, Action::Discard { card: a });
        assert_eq!(g.object_view(a).zone, Zone::Hand);
        assert_eq!(g.state.players[p.index()].cards_discarded_this_turn, 0);
        branch(&mut g, Action::Discard { card: b });
        settle(&mut g);
        let drawn = if present { 2 } else { 0 };
        assert_eq!(g.hand_count(p), drawn);
        if present {
            g.move_object(rielle, Zone::Exile);
        }
        g.move_object(rielle, Zone::Battlefield);
        assert_eq!(stats(&g, rielle), (2, 3));
        g.move_object(a, Zone::Exile);
        assert_eq!(stats(&g, rielle), (1, 3));
        let card = put(&mut g, p, "Wilt", Zone::Hand);
        g.state.players[p.index()].mana = [2; 6];
        act(&mut g, activation(card, 0));
        pay(&mut g);
        assert_eq!(g.state.stack.len(), 1);
        settle(&mut g);
        assert_eq!(g.hand_count(p), drawn + 1);
        assert_eq!(stats(&g, rielle), (2, 3));
        g.finish_cleanup();
        g.state.priority = p;
        g.state.pending = Pending::Priority;
        g.state.players[p.index()].mana = [2; 6];
        g.move_object(card, Zone::Hand);
        act(&mut g, activation(card, 0));
        pay(&mut g);
        assert_eq!(g.state.stack.len(), 2);
        settle(&mut g);
        assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 2);
    }
}
