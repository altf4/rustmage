use super::*;

#[test]
fn firebrand_archer_observes_only_own_noncreature_casts_before_they_resolve() {
    let mut game = scenario(P);
    let archer = put(&mut game, P, "Firebrand Archer", Zone::Hand);
    cast(&mut game, archer, None);
    settle(&mut game);
    assert_eq!(stats(&game, archer), (2, 1));
    let creature = put(&mut game, P, "Grizzly Bears", Zone::Hand);
    cast(&mut game, creature, None);
    assert_eq!(game.state.stack.len(), 1);
    settle(&mut game);
    let spell = put(&mut game, P, "Shock", Zone::Hand);
    let counter = put(&mut game, Q, "Negate", Zone::Hand);
    cast(&mut game, spell, Some(Target::Player(Q)));
    assert_eq!(game.state.stack.len(), 2);
    act(&mut game, Action::Pass);
    cast(&mut game, counter, Some(Target::Spell(spell)));
    assert_eq!(game.state.stack.len(), 3);
    settle(&mut game);
    assert_eq!(game.state.players[Q.index()].life, 19);
    assert_eq!(game.state.players[P.index()].life, 20);
}

#[test]
fn open_fire_deals_three_to_a_player_or_planeswalker() {
    let mut game = scenario(P);
    let spell = put(&mut game, P, "Open Fire", Zone::Hand);
    let walker = put(
        &mut game,
        Q,
        "Sorin, Imperious Bloodlord",
        Zone::Battlefield,
    );
    game.add_counter(walker, CounterKind::Loyalty, 4);
    let mut player = game.clone();
    cast(&mut player, spell, Some(Target::Player(Q)));
    settle(&mut player);
    assert_eq!(player.state.players[Q.index()].life, 17);
    assert_eq!(player.counter_count(walker, CounterKind::Loyalty), 4);
    cast(&mut game, spell, Some(Target::Card(walker)));
    settle(&mut game);
    assert_eq!(game.counter_count(walker, CounterKind::Loyalty), 1);
    assert_eq!(game.state.players[Q.index()].life, 20);
}

#[test]
fn puncturing_blow_replaces_a_later_death_on_only_the_exact_creature() {
    for leave_and_return in [false, true] {
        let mut game = scenario(P);
        let spell = put(&mut game, P, "Puncturing Blow", Zone::Hand);
        let shrink = put(&mut game, P, "Grasp of Darkness", Zone::Hand);
        let target = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
        game.state.objects[target as usize].gained_keywords = Keywords::INDESTRUCTIBLE;
        cast(&mut game, spell, Some(Target::Card(target)));
        settle(&mut game);
        let old = game.object_ref(target);
        assert_eq!(game.object_view(target).damage, 5);
        if leave_and_return {
            game.move_object(target, Zone::Exile);
            game.move_object(target, Zone::Battlefield);
            assert_ne!(game.object_ref(target), old);
        }
        cast(&mut game, shrink, Some(Target::Card(target)));
        settle(&mut game);
        assert_eq!(
            game.object_view(target).zone,
            if leave_and_return {
                Zone::Graveyard
            } else {
                Zone::Exile
            }
        );
    }
}

#[test]
fn without_weakness_protects_own_creatures_or_cycles_from_hand() {
    let mut game = scenario(P);
    let spell = put(&mut game, P, "Without Weakness", Zone::Hand);
    let ours = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let theirs = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    let mut cycle = game.clone();
    act(
        &mut cycle,
        Action::AnnounceActivate {
            card: spell,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    pay(&mut cycle);
    settle(&mut cycle);
    assert_eq!(cycle.object_view(spell).zone, Zone::Graveyard);
    assert_eq!(cycle.state.players[P.index()].cards_drawn_this_turn, 1);
    assert!(
        !cycle
            .object_view(ours)
            .keywords
            .contains(Keywords::INDESTRUCTIBLE)
    );
    act(&mut game, Action::AnnounceCast { card: spell });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(theirs),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(ours),
        },
    );
    pay(&mut game);
    settle(&mut game);
    assert!(
        game.object_view(ours)
            .keywords
            .contains(Keywords::INDESTRUCTIBLE)
    );
    next_turn(&mut game);
    assert!(
        !game
            .object_view(ours)
            .keywords
            .contains(Keywords::INDESTRUCTIBLE)
    );
}
