use super::*;

fn pay_additional(g: &mut Game) {
    pay(g);
    let stage = g.observe(g.actor().unwrap()).cast_costs.unwrap();
    let clause = stage
        .clauses
        .iter()
        .position(|item| item.clause == CastCostClause::Additional && !item.paid)
        .unwrap() as u16;
    act(g, Action::ChooseCastCost { clause });
}

fn cost(g: &Game, id: CardId) -> Action {
    Action::ChooseAdditionalCost {
        object: g.object_ref(id),
    }
}

fn duplicate(g: &mut Game, p: Player, spell: CardId) {
    let engine = put(g, p, "Lithoform Engine", Zone::Battlefield);
    act(g, activation(engine, 1));
    aim(g, Target::Spell(spell));
    pay(g);
    resolve(g);
    act(g, Action::FinishStackTargets);
    assert!(g.state.stack.last().unwrap().is_copy);
}

#[test]
fn charge_reveals_only_the_paid_hand_card_and_copies_track_the_same_incarnation() {
    let p = Player::P1;
    let mut g = scenario(p);
    let spell = put(&mut g, p, "Charge of the Forever-Beast", Zone::Hand);
    let hidden = put(&mut g, p, "Island", Zone::Hand);
    let ally = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let foreign = put(&mut g, p.other(), "Bear Cub", Zone::Hand);
    let enemy = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    g.add_counter(enemy, CounterKind::PlusOne, 5);
    let walker = put(&mut g, p, "Chandra, Flameshaper", Zone::Battlefield);
    g.add_counter(walker, CounterKind::Loyalty, 5);
    reject(&mut g, Action::AnnounceCast { card: spell });
    let revealed = put(&mut g, p, "Ashaya, Soul of the Wild", Zone::Hand);
    for _ in 0..2 {
        put(&mut g, p, "Forest", Zone::Battlefield);
    }
    let exact = g.object_ref(revealed);
    act(&mut g, Action::AnnounceCast { card: spell });
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(p.other()),
        },
    );
    assert!(g.legal_actions().contains(&target(walker)));
    act(&mut g, target(enemy));
    pay_additional(&mut g);
    for id in [hidden, foreign, ally, enemy] {
        let bad = cost(&g, id);
        reject(&mut g, bad);
    }
    assert_eq!(g.observe(p).additional_cost.unwrap().candidates, [exact]);
    assert!(g.observe(p.other()).additional_cost.is_none());
    assert!(g.observe(p.other()).known_hand.is_empty());
    let payment = cost(&g, revealed);
    branch(&mut g, payment);
    assert!(g.observe(p.other()).known_hand.contains(&exact));
    assert!(!g.observe(p.other()).objects.iter().any(|o| o.id == hidden));
    assert_eq!(g.object_view(revealed).zone, Zone::Hand);
    let mut missed = g.clone();
    missed.move_object(enemy, Zone::Hand);
    settle(&mut missed);
    assert_eq!(missed.object_view(spell).zone, Zone::Graveyard);
    duplicate(&mut g, p, spell);
    let mut moved = g.clone();
    moved.move_object(revealed, Zone::Library);
    moved.move_object(revealed, Zone::Hand);
    assert!(
        !moved
            .observe(p.other())
            .known_hand
            .contains(&moved.object_ref(revealed))
    );
    for child in [&mut g, &mut moved] {
        put(child, p, "Forest", Zone::Battlefield);
        settle(child);
    }
    assert_eq!(g.object_view(enemy).damage, 6);
    assert_eq!(moved.object_view(enemy).damage, 4);
}

#[test]
fn force_can_choose_zero_or_skip_the_damage_target_and_uses_one_discard_batch() {
    let p = Player::P0;
    let mut g = scenario(p);
    let spell = put(&mut g, p, "Channeled Force", Zone::Hand);
    let first = put(&mut g, p, "Shock", Zone::Hand);
    let second = put(&mut g, p, "Island", Zone::Hand);
    let foreign = put(&mut g, p.other(), "Shock", Zone::Hand);
    let victim = put(&mut g, p.other(), "Honey Mammoth", Zone::Battlefield);
    let walker = put(&mut g, p, "Chandra, Flameshaper", Zone::Battlefield);
    g.add_counter(walker, CounterKind::Loyalty, 5);
    put(&mut g, p, "Rielle, the Everwise", Zone::Battlefield);
    g.state.players[p.index()].mana = [0, 1, 0, 1, 0, 1];
    reject(&mut g, Action::AnnounceCast { card: spell });
    g.state.players[p.index()].mana[5] = 2;
    act(&mut g, Action::AnnounceCast { card: spell });
    reject(&mut g, Action::ChooseX { value: 3 });
    let mut zero = g.clone();
    act(&mut zero, Action::ChooseX { value: 0 });
    aim(&mut zero, Target::Player(p));
    pay(&mut zero);
    settle(&mut zero);
    assert_eq!(zero.state.players[p.index()].cards_discarded_this_turn, 0);
    assert_eq!(zero.state.players[p.index()].cards_drawn_this_turn, 0);

    branch(&mut g, Action::ChooseX { value: 2 });
    reject(&mut g, target(victim));
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(p.other()),
        },
    );
    assert!(g.legal_actions().contains(&target(walker)));
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(p),
        },
    );
    for damage in [true, false] {
        let mut child = g.clone();
        act(
            &mut child,
            if damage {
                target(victim)
            } else {
                Action::FinishTargets
            },
        );
        pay_additional(&mut child);
        let bad = cost(&child, foreign);
        reject(&mut child, bad);
        let a = cost(&child, first);
        let b = cost(&child, second);
        act(&mut child, a.clone());
        assert_eq!(child.object_view(first).zone, Zone::Hand);
        assert!(child.observe(p.other()).additional_cost.is_none());
        reject(&mut child, a);
        let mut stale = child.clone();
        stale.move_object(second, Zone::Library);
        stale.move_object(second, Zone::Hand);
        reject(&mut stale, b.clone());
        branch(&mut child, b);
        assert_eq!(child.state.players[p.index()].cards_discarded_this_turn, 2);
        assert_eq!(child.state.stack.len(), 2);
        resolve(&mut child);
        assert_eq!(child.hand_count(p), 2);
        let original = child.state.stack.last().unwrap();
        assert_eq!(original.x, Some(2));
        assert_eq!(original.mana_value(), 4);
        assert_eq!(child.state.players[p.index()].mana, [0; 6]);
        if damage {
            let mut stale = child.clone();
            stale.move_object(victim, Zone::Exile);
            settle(&mut stale);
            assert_eq!(
                stale.state.players[p.other().index()].cards_drawn_this_turn,
                2
            );
            child.state.players[p.index()].mana[5] = 3;
            duplicate(&mut child, p, spell);
            assert_eq!(child.state.stack.last().unwrap().x, Some(2));
        }
        settle(&mut child);
        assert_eq!(child.object_view(victim).damage, if damage { 4 } else { 0 });
        assert_eq!(
            child.state.players[p.other().index()].cards_drawn_this_turn,
            if damage { 4 } else { 2 }
        );
        assert_eq!(child.state.players[p.index()].cards_discarded_this_turn, 2);
    }
}

const COLORLESS_CREATURE_REVEAL: authored::CardRules = authored::CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::CREATURE)),
        &[Instruction::ExileTargetsAtMostRevealedCreaturePower],
    ),
    extras: &authored::CardExtras {
        additional_cost: Some(AdditionalCost {
            kind: EffectChoiceKind::RevealCreatureCardWithColors(ColorCount::Exactly(0)),
            filter: SacrificeFilter::CREATURE,
        }),
        ..authored::CardExtras::EMPTY
    },
    ..authored::CardRules::EMPTY
};

#[test]
fn colorless_creature_reveal_uses_live_or_last_hand_power_at_resolution() {
    let printed = Card::from_name("Unsummon").unwrap();
    let _fixture = fixture_rules::activate(&[(printed, &COLORLESS_CREATURE_REVEAL)]);
    let player = Player::P1;
    let opponent = player.other();
    let mut game = scenario(player);
    let spell = spawn(&mut game, player, printed, Zone::Hand);
    let victim = put(&mut game, opponent, "Grizzly Bears", Zone::Battlefield);
    let foreign = put(&mut game, opponent, "Ornithopter", Zone::Hand);
    let colored = put(&mut game, player, "Hill Giant", Zone::Hand);
    let noncreature = put(&mut game, player, "Mind Stone", Zone::Hand);
    let permanent = put(&mut game, player, "Ornithopter", Zone::Battlefield);
    let announce = Action::AnnounceCast { card: spell };
    reject(&mut game, announce.clone());
    let reveal = put(&mut game, player, "Karn, Legacy Reforged", Zone::Hand);
    act(&mut game, announce);
    aim(&mut game, Target::Card(victim));
    pay_additional(&mut game);
    assert!(game.observe(opponent).additional_cost.is_none());
    assert!(game.observe(opponent).known_hand.is_empty());
    for card in [foreign, colored, noncreature, permanent] {
        let unavailable = cost(&game, card);
        reject(&mut game, unavailable);
    }
    assert_eq!(
        game.observe(player).additional_cost.unwrap().candidates,
        [game.object_ref(reveal)]
    );
    let payment = cost(&game, reveal);
    branch(&mut game, payment);
    assert!(
        game.observe(opponent)
            .known_hand
            .contains(&game.object_ref(reveal))
    );
    assert_eq!(stats(&game, reveal).0, 0);

    let mut missed = game.clone();
    settle(&mut missed);
    assert_eq!(missed.object_view(victim).zone, Zone::Battlefield);
    assert_eq!(missed.object_view(spell).zone, Zone::Graveyard);

    let artifact = put(&mut game, player, "Ichor Wellspring", Zone::Battlefield);
    assert_eq!(stats(&game, reveal).0, 2);
    let mut left_hand = game.clone();
    left_hand.move_object(reveal, Zone::Library);
    left_hand.move_object(artifact, Zone::Graveyard);
    left_hand.move_object(reveal, Zone::Hand);
    assert_eq!(stats(&left_hand, reveal).0, 0);
    assert!(
        !left_hand
            .observe(opponent)
            .known_hand
            .contains(&left_hand.object_ref(reveal))
    );
    duplicate(&mut game, player, spell);
    assert_eq!(stats(&game, reveal).0, 4);
    let mut stronger_target = game.clone();
    stronger_target.add_counter(victim, CounterKind::PlusOne, 3);
    settle(&mut stronger_target);
    assert_eq!(stronger_target.object_view(victim).zone, Zone::Battlefield);

    for branch in [&mut game, &mut left_hand] {
        settle(branch);
        assert_eq!(branch.object_view(victim).zone, Zone::Exile);
        assert_eq!(branch.object_view(reveal).zone, Zone::Hand);
    }
}

#[test]
fn revealing_negative_power_does_not_meet_a_greater_negative_threshold() {
    const NEGATIVE_ONE: authored::CardRules = authored::CardRules {
        effect: Effect::Creature(-1, 3),
        ..authored::CardRules::EMPTY
    };
    const NEGATIVE_TWO: authored::CardRules = authored::CardRules {
        effect: Effect::Creature(-2, 3),
        ..authored::CardRules::EMPTY
    };
    let printed = Card::from_name("Unsummon").unwrap();
    let donor = Card::from_name("Ornithopter").unwrap();
    let victim = Card::from_name("Grizzly Bears").unwrap();
    let _fixture = fixture_rules::activate(&[
        (printed, &COLORLESS_CREATURE_REVEAL),
        (donor, &NEGATIVE_TWO),
        (victim, &NEGATIVE_ONE),
    ]);
    let player = Player::P0;
    let mut game = scenario(player);
    let spell = spawn(&mut game, player, printed, Zone::Hand);
    let donor = spawn(&mut game, player, donor, Zone::Hand);
    let victim = spawn(&mut game, player.other(), victim, Zone::Battlefield);
    act(&mut game, Action::AnnounceCast { card: spell });
    aim(&mut game, Target::Card(victim));
    pay_additional(&mut game);
    let payment = cost(&game, donor);
    act(&mut game, payment);
    assert_eq!(stats(&game, donor).0, -2);
    assert_eq!(stats(&game, victim).0, -1);
    settle(&mut game);
    assert_eq!(game.object_view(victim).zone, Zone::Battlefield);
}
