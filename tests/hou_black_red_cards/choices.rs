use super::*;

fn activation(card: CardId) -> Action {
    Action::AnnounceActivate {
        card,
        ability: 0,
        counter_payment: Counters::default(),
    }
}

#[test]
fn banewhip_separates_optional_entry_counters_from_its_sacrifice_cost() {
    let mut game = scenario(P);
    let source = put(&mut game, P, "Banewhip Punisher", Zone::Hand);
    let target = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    let pristine = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    cast(&mut game, source, None);
    pass_pair(&mut game);
    let choose = |card| Action::ChooseTarget {
        target: Target::Card(card),
    };
    act(&mut game, choose(target));
    pass_pair(&mut game);
    let mut decline = game.clone();
    act(&mut decline, Action::ChooseOptional { accept: false });
    assert_eq!(decline.counter_count(target, CounterKind::MinusOne), 0);
    act(&mut game, Action::ChooseOptional { accept: true });
    assert_eq!(game.counter_count(target, CounterKind::MinusOne), 1);
    act(&mut game, activation(source));
    reject(&mut game, choose(pristine));
    act(&mut game, choose(target));
    pay(&mut game);
    assert_eq!(game.object_view(source).zone, Zone::Graveyard);
    assert!(game.on_battlefield(target));
    let mut invalidated = game.clone();
    invalidated.pay_counters(target, &Counters::of(CounterKind::MinusOne, 1));
    settle(&mut invalidated);
    assert!(invalidated.on_battlefield(target));
    settle(&mut game);
    assert_eq!(game.object_view(target).zone, Zone::Graveyard);
}

#[test]
fn banewhip_can_target_under_solemnity_without_offering_to_place_a_counter() {
    let mut game = scenario(P);
    let source = put(&mut game, P, "Banewhip Punisher", Zone::Hand);
    let target = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    put(&mut game, Q, "Solemnity", Zone::Battlefield);

    cast(&mut game, source, None);
    pass_pair(&mut game);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(target),
        },
    );
    pass_pair(&mut game);

    assert!(
        !matches!(game.state.pending, Pending::EffectOptional { .. }),
        "a counter prohibition must skip the optional placement"
    );
    reject(&mut game, Action::ChooseOptional { accept: true });
    assert!(game.on_battlefield(target));
    assert_eq!(game.counter_count(target, CounterKind::MinusOne), 0);
}

#[test]
fn inferno_jet_hits_a_planeswalker_or_enemy_and_cycles_independently() {
    let mut game = scenario(P);
    let spell = put(&mut game, P, "Inferno Jet", Zone::Hand);
    let walker = put(&mut game, P, "Chandra, Awakened Inferno", Zone::Battlefield);
    game.add_counter(walker, CounterKind::Loyalty, 7);
    let mut cycle = game.clone();
    act(&mut cycle, activation(spell));
    pay(&mut cycle);
    assert_eq!(cycle.object_view(spell).zone, Zone::Graveyard);
    settle(&mut cycle);
    assert_eq!(cycle.state.players[P.index()].cards_drawn_this_turn, 1);
    let mut face = game.clone();
    cast(&mut face, spell, Some(Target::Player(Q)));
    settle(&mut face);
    assert_eq!(face.state.players[Q.index()].life, 14);
    act(&mut game, Action::AnnounceCast { card: spell });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(P),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(walker),
        },
    );
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.counter_count(walker, CounterKind::Loyalty), 1);
}

#[test]
fn lethal_sting_requires_a_payable_blight_before_destroying_the_target() {
    let mut game = scenario(P);
    let spell = put(&mut game, P, "Lethal Sting", Zone::Hand);
    let target = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    reject(&mut game, Action::AnnounceCast { card: spell });
    let payer = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    act(&mut game, Action::AnnounceCast { card: spell });
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(target),
        },
    );
    act(&mut game, Action::BeginOrderedCosts);
    let additional = game
        .state
        .announcing
        .as_ref()
        .unwrap()
        .cast_costs
        .as_ref()
        .unwrap()
        .clauses
        .iter()
        .position(|row| row.clause == CastCostClause::Additional)
        .unwrap() as u16;
    act(&mut game, Action::ChooseCastCost { clause: additional });
    let invalid = game.object_ref(target);
    reject(&mut game, Action::ChooseAdditionalCost { object: invalid });
    let object = game.object_ref(payer);
    act(&mut game, Action::ChooseAdditionalCost { object });
    if matches!(game.state.pending, Pending::CastCosts { .. }) {
        choose(&mut game, |action| {
            matches!(action, Action::ChooseCastCost { .. })
        });
    }
    pay(&mut game);
    assert_eq!(game.counter_count(payer, CounterKind::MinusOne), 1);
    assert!(game.on_battlefield(target));
    settle(&mut game);
    assert_eq!(game.object_view(target).zone, Zone::Graveyard);
}

#[test]
fn magmaroth_gains_an_upkeep_counter_and_removes_one_per_noncreature_cast() {
    let mut game = scenario(P);
    let source = put(&mut game, P, "Magmaroth", Zone::Battlefield);
    game.begin_step(Step::Upkeep);
    game.prepare_triggers();
    settle(&mut game);
    assert_eq!(game.counter_count(source, CounterKind::MinusOne), 1);
    game.state.step = Step::Main1;
    let creature = put(&mut game, P, "Grizzly Bears", Zone::Hand);
    cast(&mut game, creature, None);
    settle(&mut game);
    assert_eq!(game.counter_count(source, CounterKind::MinusOne), 1);
    let shock = put(&mut game, P, "Shock", Zone::Hand);
    cast(&mut game, shock, Some(Target::Player(Q)));
    assert_eq!(game.state.stack.len(), 2);
    let negate = put(&mut game, Q, "Negate", Zone::Hand);
    act(&mut game, Action::Pass);
    cast(&mut game, negate, Some(Target::Spell(shock)));
    settle(&mut game);
    assert_eq!(game.counter_count(source, CounterKind::MinusOne), 0);
    assert_eq!(game.state.players[Q.index()].life, 20);
}

#[test]
fn razaketh_tutors_privately_and_the_rite_can_cycle() {
    for creature in [false, true] {
        let mut game = scenario(P);
        let rite = put(&mut game, P, "Razaketh's Rite", Zone::Hand);
        let tutor = put(&mut game, P, "Razaketh, the Foulblooded", Zone::Battlefield);
        let searchable = put(&mut game, P, "Shock", Zone::Library);
        if creature {
            let own = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
            let foreign = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
            for keyword in [Keywords::FLYING, Keywords::TRAMPLE] {
                assert!(game.object_view(tutor).keywords.contains(keyword));
            }
            act(&mut game, activation(tutor));
            for card in [tutor, foreign] {
                let object = game.object_ref(card);
                reject(&mut game, Action::ChooseAdditionalCost { object });
            }
            let object = game.object_ref(own);
            act(&mut game, Action::ChooseAdditionalCost { object });
            pay(&mut game);
            assert_eq!(game.object_view(own).zone, Zone::Graveyard);
            assert_eq!(game.state.players[P.index()].life, 18);
            game.move_object(tutor, Zone::Graveyard);
        } else {
            let mut cycle = game.clone();
            act(&mut cycle, activation(rite));
            pay(&mut cycle);
            settle(&mut cycle);
            assert_eq!(cycle.state.players[P.index()].cards_drawn_this_turn, 1);
            cast(&mut game, rite, None);
        }
        pass_pair(&mut game);
        act(&mut game, Action::ChooseSearch { card: searchable });
        assert_eq!(game.object_view(searchable).zone, Zone::Library);
        act(&mut game, Action::FinishSearch);
        assert_eq!(game.object_view(searchable).zone, Zone::Hand);
        assert!(
            !game
                .observe(Q)
                .known_hand
                .contains(&game.object_ref(searchable))
        );
    }
}

#[test]
fn wasp_chooses_its_target_when_you_cast_a_bolas_and_can_decline_payment() {
    for accept in [false, true] {
        let mut game = scenario(P);
        let wasp = put(&mut game, P, "Wasp of the Bitter End", Zone::Battlefield);
        let victim = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
        let wrong = put(&mut game, P, "Sorin, Imperious Bloodlord", Zone::Hand);
        let bolas = put(&mut game, P, "Nicol Bolas, Dragon-God", Zone::Hand);
        assert!(game.object_view(wasp).keywords.contains(Keywords::FLYING));
        cast(&mut game, wrong, None);
        assert_eq!(game.state.stack.len(), 1);
        settle(&mut game);
        cast(&mut game, bolas, None);
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(victim),
            },
        );
        pass_pair(&mut game);
        if accept {
            let object = game.object_ref(wasp);
            act(&mut game, Action::ChooseAdditionalCost { object });
            act(&mut game, Action::PayResolutionMana { payment: [0; 6] });
            assert_eq!(game.object_view(wasp).zone, Zone::Graveyard);
            assert_eq!(game.object_view(victim).zone, Zone::Graveyard);
        } else {
            act(&mut game, Action::DeclineResolutionMana);
            assert!(game.on_battlefield(wasp) && game.on_battlefield(victim));
        }
        settle(&mut game);
        assert!(game.on_battlefield(bolas));
    }
}
