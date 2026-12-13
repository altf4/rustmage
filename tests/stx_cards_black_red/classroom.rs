use super::*;

fn learn(game: &mut Game, player: Player) {
    until(game, |state| state.observe(player).decision == "learn");
    assert!(
        game.observe(player.other())
            .outside_choice
            .unwrap()
            .pool
            .is_none()
    );
}

#[test]
fn replacing_learning_recovers_one_exact_owned_card_after_the_preceding_spell_instructions() {
    let p = Player::P1;
    for lesson in [8793, 8801, 8879] {
        let mut g = scenario(p);
        let phoenix = spawn(&mut g, p, identity(8807), Zone::Graveyard);
        let foreign = spawn(&mut g, p.other(), identity(8807), Zone::Graveyard);
        let creature = put(&mut g, p, "Bear Cub", Zone::Battlefield);
        let spell = spawn(&mut g, p, identity(lesson), Zone::Hand);
        let target = match lesson {
            8793 => Some(Target::Card(creature)),
            8801 => Some(Target::Player(p.other())),
            _ => None,
        };
        cast(&mut g, spell, target);
        learn(&mut g, p);
        match lesson {
            8793 => {
                assert_eq!(stats(&g, creature), (5, 3));
                assert!(g.object_view(creature).keywords.contains(Keywords::TRAMPLE));
            }
            8801 => assert_eq!(g.state.players[p.other().index()].life, 17),
            8879 => assert_eq!(g.state.players[p.index()].life, 24),
            _ => unreachable!(),
        }
        let object = g.object_ref(foreign);
        reject(&mut g, Action::SelectGraveyardReturn { object });
        let mut pass = g.clone();
        act(&mut pass, Action::DeclineOutsideCards);
        settle(&mut pass);
        assert_eq!(pass.object_view(phoenix).zone, Zone::Graveyard);
        let object = g.object_ref(phoenix);
        branch_choice(&mut g, Action::SelectGraveyardReturn { object });
        settle(&mut g);
        assert!(g.on_battlefield(phoenix));
        assert!(
            g.object_view(phoenix)
                .keywords
                .contains(Keywords::FLYING.union(Keywords::HASTE))
        );
    }
}

#[test]
fn a_searched_basic_forest_is_tapped_before_the_learner_chooses_and_a_creature_entry_also_learns() {
    let p = Player::P0;
    let mut g = scenario(p);
    let choice = put(&mut g, p, "Forest", Zone::Library);
    let island = put(&mut g, p, "Island", Zone::Library);
    let discard = spawn(&mut g, p, identity(8808), Zone::Hand);
    let field = spawn(&mut g, p, identity(8825), Zone::Hand);
    cast(&mut g, field, None);
    pass_pair(&mut g);
    reject(&mut g, Action::ChooseSearch { card: island });
    branch_choice(&mut g, Action::ChooseSearch { card: choice });
    if g.legal_actions().contains(&Action::FinishSearch) {
        act(&mut g, Action::FinishSearch);
    }
    learn(&mut g, p);
    assert!(g.on_battlefield(choice) && g.object_view(choice).tapped);
    assert!(!g.observe(p.other()).objects.iter().any(|o| o.id == discard));
    let before = g.state.players[p.index()].cards_drawn_this_turn;
    act(&mut g, Action::Discard { card: discard });
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, before + 1);
    let prof = spawn(&mut g, p, identity(8827), Zone::Hand);
    cast(&mut g, prof, None);
    learn(&mut g, p);
    assert!(g.on_battlefield(prof));
    assert!(g.object_view(prof).keywords.contains(Keywords::TRAMPLE));
    act(&mut g, Action::DeclineOutsideCards);
    settle(&mut g);
}

#[test]
fn source_sacrifice_uses_the_stack_and_returns_a_graveyard_spell_only_at_resolution() {
    let p = Player::P0;
    let mut g = scenario(p);
    let source = spawn(&mut g, p, identity(8806), Zone::Battlefield);
    let taxed = spawn(&mut g, p, identity(8833), Zone::Battlefield);
    let spell = spawn(&mut g, p, identity(8808), Zone::Graveyard);
    let creature = put(&mut g, p, "Bear Cub", Zone::Graveyard);
    assert!(g.object_view(source).keywords.contains(Keywords::REACH));
    assert!(g.object_view(taxed).keywords.contains(Keywords::DEFENDER));
    let mut off = g.clone();
    off.state.step = Step::Upkeep;
    reject(&mut off, activation(source, 0));
    act(&mut g, activation(source, 0));
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(creature),
        },
    );
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(spell),
        },
    );
    finish_targets(&mut g);
    pay(&mut g);
    assert_eq!(g.object_view(source).zone, Zone::Graveyard);
    assert_eq!(g.object_view(spell).zone, Zone::Graveyard);
    settle(&mut g);
    assert_eq!(g.object_view(spell).zone, Zone::Hand);
    act(&mut g, activation(taxed, 0));
    if g.legal_actions()
        .iter()
        .any(|action| matches!(action, Action::PayCosts { .. }))
    {
        pay(&mut g);
    }
    settle(&mut g);
    assert!(g.object_view(taxed).tapped);
    assert_eq!(g.state.players[p.index()].life, 21);
    act(&mut g, activation(taxed, 1));
    pay(&mut g);
    assert_eq!(g.object_view(taxed).zone, Zone::Graveyard);
    learn(&mut g, p);
    act(&mut g, Action::DeclineOutsideCards);
    settle(&mut g);
}

#[test]
fn temporary_keyword_pump_and_magecraft_stack_independently_above_the_spell() {
    let p = Player::P1;
    let mut g = scenario(p);
    let artist = spawn(&mut g, p, identity(8809), Zone::Battlefield);
    let pupil = spawn(&mut g, p, identity(8821), Zone::Battlefield);
    let other = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let boost = spawn(&mut g, p, identity(8810), Zone::Hand);
    cast(&mut g, boost, Some(Target::Card(other)));
    until(&mut g, |g| {
        g.counter_count(pupil, CounterKind::PlusOne) == 1
            && active_tokens(g, p, identity(5302)).len() == 1
    });
    assert_eq!(g.object_view(boost).zone, Zone::Stack);
    assert_eq!(stats(&g, other), (3, 3));
    settle(&mut g);
    assert_eq!(stats(&g, other), (5, 3));
    assert!(
        g.object_view(other)
            .keywords
            .contains(Keywords::FIRST_STRIKE)
    );
    assert_eq!(active_tokens(&g, p, identity(5302)).len(), 2);
    assert_eq!(stats(&g, artist), (4, 2));
    act(&mut g, activation(pupil, 0));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.counter_count(pupil, CounterKind::PlusOne), 2);
}

#[test]
fn creature_tokens_share_their_matching_factory_and_retain_their_own_entry_counters() {
    let p = Player::P0;
    let mut g = scenario(p);
    for _ in 0..2 {
        put(&mut g, p, "Forest", Zone::Battlefield);
    }
    let spell = spawn(&mut g, p, identity(8830), Zone::Hand);
    cast(&mut g, spell, None);
    settle(&mut g);
    let first = active_tokens(&g, p, identity(5347))[0];
    assert_eq!(stats(&g, first), (2, 2));
    let bio = spawn(&mut g, p, identity(8873), Zone::Hand);
    cast(&mut g, bio, None);
    settle(&mut g);
    assert_eq!(stats(&g, first), (3, 3));
    let all = active_tokens(&g, p, identity(5347));
    assert_eq!(all.len(), 2);
    let second = *all.iter().find(|&&card| card != first).unwrap();
    assert_eq!(stats(&g, second), (1, 1));
    let professor = spawn(&mut g, p, identity(8834), Zone::Hand);
    cast(&mut g, professor, None);
    settle(&mut g);
    let pest = active_tokens(&g, p, identity(8985))[0];
    let life = g.state.players[p.index()].life;
    let removal = put(&mut g, p, "Murder", Zone::Hand);
    cast(&mut g, removal, Some(Target::Card(pest)));
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].life, life + 1);
}
