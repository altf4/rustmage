use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const RED: Mana = [0, 0, 0, 1, 0, 0];
const LAND: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::AddMana(ManaProduction::Fixed(RED)),
            Instruction::damage_players(PlayerSet::Controller, 1),
        ],
        sorcery: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};

const PAINFUL_CREATURE: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    ..LAND
};

const TRIPLE: ReplacementSpec = ReplacementSpec::MultiplyControlledDamage(3);
const MULTIPLIER: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(0, TRIPLE)],
    }],
    ..CardRules::EMPTY
};

fn mana(card: CardId) -> Action {
    Action::ActivateMana {
        card,
        ability: 0,
        counter_payment: Counters::default(),
        payment: [0; 6],
        production: RED,
    }
}

#[test]
fn self_damage_resolves_at_priority_and_survives_later_rollback() {
    let land = Card::from_name("Hidden Cataract").unwrap();
    let _rules = fixture_rules::activate(&[(land, &LAND)]);
    let p = Player::P0;
    let mut game = scenario(p);
    game.state.players[p.index()].life = 2;
    game.state.players[p.index()].mana = [0; 6];
    let source = spawn(&mut game, p, land, Zone::Battlefield);
    let spell = put(&mut game, p, "Shock", Zone::Hand);
    reject(&mut game, Action::AnnounceCast { card: spell });
    let mut lethal = game.clone();
    lethal.state.players[p.index()].life = 1;
    act(&mut lethal, mana(source));
    assert!(lethal.state.outcome.is_some());
    let saved = game.snapshot();
    let mut indexed = game.clone();
    let action = mana(source);
    let i = indexed
        .legal_actions()
        .iter()
        .position(|a| *a == action)
        .unwrap();
    indexed.apply_index(p, indexed.revision(), i).unwrap();
    act(&mut game, action);
    assert_eq!(indexed.snapshot(), game.snapshot());
    assert_eq!(game.state.players[p.index()].life, 1);
    assert_eq!(game.state.players[p.index()].mana, RED);
    assert!(
        game.state.objects[source as usize]
            .incarnation_history
            .dealt_damage()
    );
    assert!(game.state.outcome.is_none());
    assert!(game.state.stack.is_empty());
    let forest = put(&mut game, p, "Forest", Zone::Battlefield);
    game.state.cast_rollback = Some(Box::new(cast_rollback::CastRollback::new(
        game.state.clone(),
        p,
        spell,
    )));
    act(&mut game, Action::AnnounceCast { card: spell });
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(p.other()),
        },
    );
    let mut paid = game.clone();
    pay(&mut paid);
    assert_eq!(paid.object_view(spell).zone, Zone::Stack);

    act(&mut game, Action::TapMana { card: forest });
    game.finish_cast_rollback(false);
    for keep in [false, true] {
        let mut branch = game.clone();
        act(&mut branch, Action::ChooseManaRollback { keep });
        assert_eq!(branch.state.players[p.index()].life, 1);
        assert!(branch.object_view(source).tapped);
        assert!(
            branch.state.objects[source as usize]
                .incarnation_history
                .dealt_damage()
        );
        assert_eq!(branch.object_view(forest).tapped, keep);
        assert_eq!(
            branch.state.players[p.index()].mana,
            [0, 0, 0, 1, u32::from(keep), 0]
        );
    }
    indexed.restore(&saved).unwrap();
    assert_eq!(indexed.state.players[p.index()].life, 2);
    assert!(!indexed.state.objects[source as usize].tapped);
}

#[test]
fn mana_damage_obeys_lifelink_and_damage_multipliers() {
    let multiplier = Card::from_name("Candy Trail").unwrap();
    let land = Card::from_name("Hidden Cataract").unwrap();
    let _rules = fixture_rules::activate(&[(land, &LAND), (multiplier, &MULTIPLIER)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let source = spawn(&mut game, p, land, Zone::Battlefield);
    game.state.objects[source as usize].gained_keywords = Keywords::LIFELINK;
    spawn(&mut game, p, multiplier, Zone::Battlefield);
    act(&mut game, mana(source));
    let player = &game.state.players[p.index()];
    assert_eq!(player.life, 20);
    assert_eq!(player.life_lost_this_turn, 3);
    assert_eq!(player.life_gained_this_turn, 3);
    assert!(game.state.stack.is_empty());
}

const PAID: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        guard: ActivationGuard::Always,
        exhaust: false,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        cost: ActivationCost {
            colored: RED,
            life: 2,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::draw(1)],
        sorcery: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
const PROTECTION: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::PlayerProtectionUntilNextTurn],
    ),
    ..CardRules::EMPTY
};

#[test]
fn prior_painland_damage_can_leave_insufficient_life_for_an_activation() {
    let land = Card::from_name("Hidden Cataract").unwrap();
    let fee = Card::from_name("Short Bow").unwrap();
    let shield = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(land, &LAND), (fee, &PAID), (shield, &PROTECTION)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let source = spawn(&mut game, p, land, Zone::Battlefield);
    let paid = spawn(&mut game, p, fee, Zone::Battlefield);
    let shield = spawn(&mut game, p, shield, Zone::Hand);
    let mut protected = game.clone();
    cast(&mut protected, shield, None);
    settle(&mut protected);
    let announce = Action::AnnounceActivate {
        card: paid,
        ability: 0,
        counter_payment: Counters::default(),
    };
    for g in [&mut game, &mut protected] {
        g.state.players[p.index()].life = 2;
        g.state.players[p.index()].mana = [0; 6];
    }
    reject(&mut game, announce.clone());
    act(&mut game, mana(source));
    assert_eq!(game.state.players[p.index()].life, 1);
    reject(&mut game, announce.clone());
    reject(&mut protected, announce.clone());
    act(&mut protected, mana(source));
    act(&mut protected, announce);
    assert_eq!(protected.state.players[p.index()].life, 2);
    assert!(
        !protected.state.objects[source as usize]
            .incarnation_history
            .dealt_damage()
    );
    pay(&mut protected);
    assert_eq!(protected.state.players[p.index()].life, 0);
}

#[test]
fn selective_rollback_keeps_actual_damage_when_a_multiplier_sacrifice_is_reversed() {
    const SAC_MANA: Mana = [0, 0, 0, 0, 0, 1];
    const SAC_MULTIPLIER: CardRules = CardRules {
        activated: &[ActivatedAbility {
            guard: ActivationGuard::Always,
            exhaust: false,
            origin: ActivationOrigin::Battlefield,
            cycling: false,
            cost: ActivationCost {
                sacrifice: true,
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::AddMana(ManaProduction::Fixed(SAC_MANA))],
            sorcery: false,
            once_per_turn: false,
        }],
        ..MULTIPLIER
    };
    let land = Card::from_name("Hidden Cataract").unwrap();
    let artifact = Card::from_name("Candy Trail").unwrap();
    let _rules = fixture_rules::activate(&[(land, &LAND), (artifact, &SAC_MULTIPLIER)]);
    let p = Player::P1;
    let mut game = scenario(p);
    let source = spawn(&mut game, p, land, Zone::Battlefield);
    let multiplier = spawn(&mut game, p, artifact, Zone::Battlefield);
    let spell = put(&mut game, p, "Shock", Zone::Hand);
    game.state.players[p.index()].mana = [0; 6];
    game.state.cast_rollback = Some(Box::new(cast_rollback::CastRollback::new(
        game.state.clone(),
        p,
        spell,
    )));
    reject(&mut game, Action::AnnounceCast { card: spell });
    record_mana_receipt(
        &mut game,
        Action::ActivateMana {
            card: multiplier,
            ability: 0,
            counter_payment: Counters::default(),
            payment: [0; 6],
            production: SAC_MANA,
        },
    );
    record_mana_receipt(&mut game, mana(source));
    assert_eq!(game.state.players[p.index()].life, 19);
    game.finish_cast_rollback(false);
    act(&mut game, Action::ChooseManaRollback { keep: false });
    act(&mut game, Action::ChooseManaRollback { keep: true });
    assert_eq!(game.object_view(multiplier).zone, Zone::Battlefield);
    assert_eq!(game.state.players[p.index()].mana, RED);
    assert_eq!(game.state.players[p.index()].life, 19);
    assert_eq!(game.object_view(spell).zone, Zone::Hand);
}

const WHITE: Mana = [1, 0, 0, 0, 0, 0];
const fn gated_mana(value: StatValue, minimum: u16) -> ActivatedAbility {
    ActivatedAbility {
        guard: ActivationGuard::StatAtLeast { value, minimum },
        origin: ActivationOrigin::Battlefield,
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::AddMana(ManaProduction::Fixed(WHITE))],
        sorcery: false,
        once_per_turn: false,
        exhaust: false,
        cycling: false,
    }
}
const DISTINCT: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[gated_mana(
        StatValue::DistinctControlledDamageSourcesThisTurn,
        2,
    )],
    ..CardRules::EMPTY
};
const COLOR: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[gated_mana(
        StatValue::NoncombatDamageDealtByColorThisTurn(ChoiceColor::Red),
        2,
    )],
    ..CardRules::EMPTY
};
const FEE: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            colored: WHITE,
            generic: 1,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        targets: TargetPlan::NONE,
        program: &[Instruction::gain_life(1)],
        exhaust: false,
        cycling: false,
        sorcery: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
#[test]
fn manual_damage_enables_the_real_colored_source_before_payment() {
    let producer = Card::from_name("Hidden Cataract").unwrap();
    let fee = Card::from_name("Short Bow").unwrap();
    let multiplier = Card::from_name("Candy Trail").unwrap();
    for (guard, amplified, required_sources) in [
        (&DISTINCT, false, 2),
        (&COLOR, false, 2),
        (&COLOR, true, 1),
        (&DISTINCT, true, 2),
    ] {
        let _scope = fixture_rules::activate(&[
            (Card::HillGiant, &PAINFUL_CREATURE),
            (producer, guard),
            (fee, &FEE),
            (multiplier, &MULTIPLIER),
        ]);
        let p = Player::P0;
        let mut g = scenario(p);
        let paid = spawn(&mut g, p, fee, Zone::Battlefield);
        let land = spawn(&mut g, p, producer, Zone::Battlefield);
        let first = put(&mut g, p, "Hill Giant", Zone::Battlefield);
        if amplified {
            spawn(&mut g, p, multiplier, Zone::Battlefield);
        }
        g.state.players[p.index()].mana = [0; 6];
        let announce = Action::AnnounceActivate {
            card: paid,
            ability: 0,
            counter_payment: Counters::default(),
        };
        let gated = Action::ActivateMana {
            card: land,
            ability: 0,
            payment: [0; 6],
            counter_payment: Counters::default(),
            production: WHITE,
        };
        reject(&mut g, gated.clone());
        if required_sources == 2 {
            reject(&mut g, announce.clone());
        }
        let mut sources = vec![first];
        if required_sources == 2 {
            sources.push(put(&mut g, p, "Hill Giant", Zone::Battlefield));
        }
        reject(&mut g, announce.clone());
        for id in sources {
            act(&mut g, mana(id));
        }
        let before = g.snapshot();
        let index = g
            .legal_actions()
            .iter()
            .position(|a| *a == announce)
            .unwrap();
        let mut indexed = g.clone();
        indexed.apply_index(p, g.revision(), index).unwrap();
        act(&mut g, announce);
        assert_eq!(g.snapshot(), indexed.snapshot());
        indexed.restore(&before).unwrap();
        assert_eq!(indexed.snapshot(), before);
        act(&mut g, gated);
        pay(&mut g);
        settle(&mut g);
        let actual_damage = required_sources * if amplified { 3 } else { 1 };
        assert_eq!(
            g.state.players[p.index()].life,
            21 - i128::from(actual_damage)
        );
        assert!(g.damage_turn_facts(p).received_noncombat);
        assert!(!g.damage_turn_facts(p.other()).received_noncombat);
        assert_eq!(
            g.state.players[p.index()].noncombat_damage_dealt_by_color_this_turn[3],
            actual_damage as u128
        );
    }
}

#[test]
fn only_actual_hits_credit_the_exact_source_and_unlock_opposing_damage_guards() {
    use rustmage_core::engine::{
        ability_world::CharacteristicWorld,
        funding::{FundingGoal, FundingState},
    };
    let shield = Card::from_name("Opt").unwrap();
    let _scope =
        fixture_rules::activate(&[(Card::HillGiant, &PAINFUL_CREATURE), (shield, &PROTECTION)]);
    let p = Player::P1;
    let mut parent = scenario(p);
    let id = put(&mut parent, p, "Hill Giant", Zone::Battlefield);
    let shield = spawn(&mut parent, p, shield, Zone::Hand);
    let reference = parent.object_ref(id);
    for protected in [false, true] {
        let mut game = parent.clone();
        if protected {
            cast(&mut game, shield, None);
            settle(&mut game);
        }
        let snapshot = game.snapshot();
        let goal = FundingGoal {
            actor: p,
            required: RED,
            generic: 0,
            reserve: None,
            source: None,
        };
        let world = FundingState::from_game(&game, &goal);
        assert!(world.visit_mana_damage(reference, None, 1, &mut |once| {
            once.clone()
                .visit_mana_damage(reference, None, 1, &mut |twice| {
                    let hits = twice.damage_turn(p);
                    let expected: &[ObjectRef] = if protected {
                        &[]
                    } else {
                        std::slice::from_ref(&reference)
                    };
                    assert_eq!(hits.sources, expected);
                    assert_eq!(
                        hits.dealt_by_color,
                        &[0, 0, 0, if protected { 0 } else { 2 }, 0]
                    );
                    assert_eq!(hits.received_noncombat, !protected);
                    assert_eq!(
                        twice.guard_available(
                            ActivationGuard::OpponentNoncombatDamageThisTurn,
                            id,
                            p.other(),
                            TextChanges::default(),
                        ),
                        !protected
                    );
                    assert!(!twice.guard_available(
                        ActivationGuard::OpponentNoncombatDamageThisTurn,
                        id,
                        p,
                        TextChanges::default(),
                    ));
                    assert_eq!(twice.damage_turn(p.other()).sources, &[]);
                    true
                })
        }));
        assert_eq!(game.snapshot(), snapshot);
    }
}

#[test]
fn a_lifelink_painland_unlocks_a_numerical_life_gain_mana_guard_before_payment() {
    const LINK: CardRules = CardRules {
        keywords: Keywords::LIFELINK,
        ..PAINFUL_CREATURE
    };
    const GATE: CardRules = CardRules {
        activated: &[gated_mana(StatValue::LifeGainedThisTurn, 2)],
        ..LAND
    };
    let gate = Card::from_name("Hidden Cataract").unwrap();
    let fee = Card::from_name("Short Bow").unwrap();
    let multiplier = Card::from_name("Candy Trail").unwrap();
    let _scope = fixture_rules::activate(&[
        (Card::HillGiant, &LINK),
        (gate, &GATE),
        (fee, &FEE),
        (multiplier, &MULTIPLIER),
    ]);
    let p = Player::P1;
    let mut game = scenario(p);
    game.state.players[p.index()].mana = [0; 6];
    let source = spawn(&mut game, p, Card::HillGiant, Zone::Battlefield);
    let gate = spawn(&mut game, p, gate, Zone::Battlefield);
    let fee = spawn(&mut game, p, fee, Zone::Battlefield);
    let announce = Action::AnnounceActivate {
        card: fee,
        ability: 0,
        counter_payment: Counters::default(),
    };
    let gated = Action::ActivateMana {
        card: gate,
        ability: 0,
        counter_payment: Counters::default(),
        payment: [0; 6],
        production: WHITE,
    };
    reject(&mut game, announce.clone());
    spawn(&mut game, p, multiplier, Zone::Battlefield);
    reject(&mut game, gated.clone());
    reject(&mut game, announce.clone());
    act(&mut game, mana(source));
    assert_eq!(game.state.players[p.index()].life_gained_this_turn, 3);
    assert_eq!(game.state.players[p.index()].life_lost_this_turn, 3);
    act(&mut game, announce);
    act(&mut game, gated);
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.state.players[p.index()].life, 21);
}

#[test]
fn redirected_mana_damage_preserves_counter_recipient_history_for_later_entries() {
    use rustmage_core::engine::{
        ability_world::CharacteristicWorld,
        funding::{FundingGoal, FundingState},
    };
    let land = Card::from_name("Hidden Cataract").unwrap();
    let _scope = fixture_rules::activate(&[(land, &LAND)]);
    let p = Player::P1;
    let mut game = scenario(p);
    let pain = spawn(&mut game, p, land, Zone::Battlefield);
    let recipient = put(
        &mut game,
        p,
        "Anti-Venom, Horrifying Healer",
        Zone::Battlefield,
    );
    let aura = put(&mut game, p, "With Great Power . . .", Zone::Hand);
    cast(&mut game, aura, Some(Target::Card(recipient)));
    settle(&mut game);
    let entrant = put(&mut game, p, "Grizzly Bears", Zone::Hand);
    let movement = game.entry_move(entrant, Zone::Battlefield, false);
    let guard = StepGuard::ReceivedPlusOneCounterOnPermanentThisTurn;
    let goal = FundingGoal {
        actor: p,
        required: RED,
        generic: 0,
        reserve: None,
        source: None,
    };
    let funding = FundingState::from_game(&game, &goal);
    let reference = game.object_ref(pain);
    assert!(!funding.entry_guard(guard, &movement));
    assert!(funding.visit_mana_damage(reference, None, 1, &mut |one| {
        assert!(one.entry_guard(guard, &movement));
        assert_eq!(one.counter_count(recipient, CounterKind::PlusOne), 1);
        one.clone()
            .visit_mana_damage(reference, None, 1, &mut |two| {
                assert!(two.entry_guard(guard, &movement));
                assert_eq!(two.counter_count(recipient, CounterKind::PlusOne), 2);
                true
            })
    }));
    assert_eq!(game.counter_count(recipient, CounterKind::PlusOne), 0);
    act(&mut game, mana(pain));
    settle(&mut game);
    assert_eq!(game.counter_count(recipient, CounterKind::PlusOne), 1);
    assert!(game.plus_one_counter_recipients()[p.index()]);
    assert_eq!(game.state.players[p.index()].life, 20);
}
