use super::*;

#[test]
fn named_spell_deck_exemption_is_separate_from_an_optional_resolution_payment() {
    let approach = identity(8791);
    let sixty = vec![approach; 60];
    for rules in [DeckRules::Constructed, DeckRules::Freeform] {
        assert!(
            Game::new(Config {
                decks: [sixty.clone(), vec![Card::Forest; 60]],
                starting_player: Player::P1,
                seed: 1193,
                deck_rules: rules
            })
            .is_ok()
        );
    }
    let p = Player::P1;
    let mut game = scenario(p);
    let own = [(); 4].map(|_| spawn(&mut game, p, approach, Zone::Graveyard));
    let other = spawn(&mut game, p.other(), approach, Zone::Graveyard);
    let spell = spawn(&mut game, p, approach, Zone::Hand);
    let dragon = put(&mut game, p, "Shivan Dragon", Zone::Library);
    cast(&mut game, spell, None);
    pass_pair(&mut game);
    assert_eq!(game.state.players[p.other().index()].life, 17);
    let wrong = game.object_ref(other);
    reject(&mut game, Action::SelectResolutionExile { object: wrong });
    for &id in &own[..3] {
        let object = game.object_ref(id);
        act(&mut game, Action::SelectResolutionExile { object });
        assert_eq!(game.object_ref(id), object);
    }
    let mut decline = game.clone();
    act(&mut decline, Action::DeclineEffectPayment);
    settle(&mut decline);
    assert_eq!(decline.object_view(spell).zone, Zone::Graveyard);
    assert!(
        own.iter()
            .all(|&id| decline.object_view(id).zone == Zone::Graveyard)
    );
    let object = game.object_ref(own[3]);
    branch_choice(&mut game, Action::SelectResolutionExile { object });
    act(&mut game, Action::ChooseSearch { card: dragon });
    if game.legal_actions().contains(&Action::FinishSearch) {
        act(&mut game, Action::FinishSearch);
    }
    settle(&mut game);
    assert!(
        own.iter()
            .copied()
            .chain([spell])
            .all(|id| game.object_view(id).zone == Zone::Exile)
    );
    assert!(game.on_battlefield(dragon));
    assert_eq!(game.object_view(other).zone, Zone::Graveyard);
}

#[test]
fn choosing_x_charges_each_symbol_once_and_damage_does_not_depend_on_the_number_of_targets() {
    let p = Player::P0;
    let mut g = scenario(p);
    let card = spawn(&mut g, p, identity(8789), Zone::Hand);
    let giant = put(&mut g, p.other(), "Gigantosaurus", Zone::Battlefield);
    g.state.players[p.index()].mana = [0, 0, 0, 2, 0, 6];
    act(&mut g, Action::AnnounceCast { card });
    reject(&mut g, Action::ChooseX { value: 3 });
    branch_choice(&mut g, Action::ChooseX { value: 2 });
    let mut none = g.clone();
    act(&mut none, Action::FinishTargets);
    pay(&mut none);
    settle(&mut none);
    assert_eq!(none.state.players[p.other().index()].life, 20);
    assert!(none.on_battlefield(giant));
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(p.other()),
        },
    );
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(p.other()),
        },
    );
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(giant),
        },
    );
    finish_targets(&mut g);
    pay(&mut g);
    assert_eq!(g.state.players[p.index()].mana, [0; 6]);
    settle(&mut g);
    assert_eq!(g.state.players[p.other().index()].life, 10);
    assert_eq!(g.object_view(giant).zone, Zone::Graveyard);
}

#[test]
fn preventing_a_sweep_removes_its_death_replacement_from_that_creature_only() {
    let p = Player::P0;
    let mut g = scenario(p);
    let spell = spawn(&mut g, p, identity(8790), Zone::Hand);
    let watcher = spawn(&mut g, p, identity(8797), Zone::Battlefield);
    let victim = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let protected = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    let dragon = put(&mut g, p.other(), "Shivan Dragon", Zone::Battlefield);
    let artifact = put(&mut g, p, "Short Bow", Zone::Graveyard);
    let enemy = put(&mut g, p.other(), "Murder", Zone::Graveyard);
    reject(&mut g, Action::AnnounceCast { card: spell });
    let fee = put(&mut g, p, "Murder", Zone::Graveyard);
    g.add_counter(protected, CounterKind::Shield, 1);
    act(&mut g, Action::AnnounceCast { card: spell });
    for id in [artifact, enemy] {
        let object = g.object_ref(id);
        reject(&mut g, Action::ChooseAdditionalCost { object });
    }
    let object = g.object_ref(fee);
    branch_choice(&mut g, Action::ChooseAdditionalCost { object });
    pay(&mut g);
    until(&mut g, |g| g.object_view(spell).zone == Zone::Exile);
    assert_eq!(g.object_view(fee).zone, Zone::Exile);
    assert_eq!(g.object_view(victim).zone, Zone::Exile);
    assert!(g.on_battlefield(protected));
    assert_eq!(g.counter_count(protected, CounterKind::Shield), 0);
    assert_eq!(g.object_view(dragon).damage, 0);
    assert_eq!(g.object_view(watcher).zone, Zone::Exile);
    assert_eq!(g.state.players[p.other().index()].life, 19);
    let later = put(&mut g, p, "Murder", Zone::Hand);
    cast(&mut g, later, Some(Target::Card(protected)));
    settle(&mut g);
    assert_eq!(g.object_view(protected).zone, Zone::Graveyard);
}

#[test]
fn immediate_mana_can_be_obtained_before_casting_but_the_source_returns_to_its_owner() {
    let p = Player::P1;
    let mut g = scenario(p);
    let source = spawn(&mut g, p.other(), identity(8798), Zone::Battlefield);
    g.change_controller(g.object_ref(source), p);
    let spell = put(&mut g, p, "Goblin Piker", Zone::Hand);
    g.state.players[p.index()].mana = [0, 0, 0, 1, 0, 0];
    let output = [0, 0, 0, 1, 0, 2];
    let mana = Action::AnnounceMana {
        card: source,
        ability: 0,
        counter_payment: Counters::default(),
        production: output,
    };
    reject(&mut g, Action::AnnounceCast { card: spell });
    let mut timing = g.clone();
    timing.state.step = Step::Upkeep;
    reject(&mut timing, mana.clone());
    branch_choice(&mut g, mana);
    let object = g.object_ref(source);
    act(&mut g, Action::ChooseAdditionalCost { object });
    pay(&mut g);
    assert_eq!(g.object_view(source).zone, Zone::Hand);
    assert_eq!(g.object_view(source).owner, p.other());
    assert!(g.state.stack.is_empty());
    assert_eq!(g.state.players[p.index()].mana, output);
    cast(&mut g, spell, None);
    settle(&mut g);
    assert!(g.on_battlefield(spell));
}

#[test]
fn prevention_and_a_failed_counter_leave_the_two_damage_spells_with_different_results() {
    let p = Player::P1;
    for (id, expected_life, removed) in [(8800, 20, true), (8805, 17, false)] {
        let mut g = scenario(p);
        let creature = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
        let spell = spawn(&mut g, p, identity(id), Zone::Hand);
        cast(&mut g, spell, Some(Target::Card(creature)));
        let mut answered = g.clone();
        let counter = put(&mut answered, p.other(), "Negate", Zone::Hand);
        if answered.actor() != Some(p.other()) {
            act(&mut answered, Action::Pass);
        }
        cast(&mut answered, counter, Some(Target::Spell(spell)));
        settle(&mut answered);
        assert_eq!(
            answered.object_view(creature).zone,
            if removed {
                Zone::Graveyard
            } else {
                Zone::Battlefield
            }
        );
        g.add_counter(creature, CounterKind::Shield, 1);
        settle(&mut g);
        assert!(g.on_battlefield(creature));
        assert_eq!(g.object_view(creature).damage, 0);
        assert_eq!(g.state.players[p.other().index()].life, expected_life);
    }
}
