//! Distinguish separate damage events from simultaneous hits and retain the
//! actual source and recipient information through the replacement pipeline.
use crate::eld::branch;
use crate::support::*;
use Player::{P0, P1};
use rustmage_core::{
    cards::authored::{CardRules, one},
    cards::*,
    engine::*,
};

const REMOVE_ONE: ReplacementSpec =
    ReplacementSpec::PreventSelfDamageAndRemoveOneCounter(CounterKind::PlusOne);
const WARD: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(0, REMOVE_ONE)],
    }],
    ..CardRules::EMPTY
};
const BYPASS: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::ControlledCreatureCombatDamageCantBePrevented],
    }],
    ..CardRules::EMPTY
};
fn deal(g: &mut Game, hits: &[DamageEvent]) {
    g.apply_damage_batch(hits);
    g.advance_replacements(false);
    for _ in 0..8 {
        if !matches!(g.state.pending, Pending::Replacement { .. }) {
            break;
        }
        choose(g, |a| {
            matches!(
                a,
                Action::ChooseDamageEvent { .. } | Action::ChooseReplacement { .. }
            )
        });
    }
    assert!(!matches!(g.state.pending, Pending::Replacement { .. }));
    g.state_based_actions();
    g.prepare_triggers();
}
#[test]
fn a_single_counter_covers_simultaneous_hits_and_source_specific_bypass_still_removes_it() {
    let _rules = fixture_rules::activate(&[
        (Card::HillGiant, &WARD),
        (Card::from_name("Bear Cub").unwrap(), &BYPASS),
    ]);
    let mut g = scenario(P0);
    let ward = put(&mut g, P1, "Hill Giant", Zone::Battlefield);
    g.add_counter(ward, CounterKind::PlusOne, 4);
    let left = put(&mut g, P0, "Grizzly Bears", Zone::Battlefield);
    let right = put(&mut g, P0, "Grizzly Bears", Zone::Battlefield);
    let both = [left, right].map(|dealer| DamageEvent {
        source: g.damage_source(dealer),
        target: Target::Card(ward),
        amount: 5,
        combat: true,
        preventable: true,
    });
    deal(&mut g, &both);
    assert_eq!(g.object_view(ward).damage, 0);
    assert_eq!(g.counter_count(ward, CounterKind::PlusOne), 3);
    put(&mut g, P0, "Bear Cub", Zone::Battlefield);
    let friendly = put(&mut g, P1, "Grizzly Bears", Zone::Battlefield);
    let foe_hit = DamageEvent {
        source: g.damage_source(friendly),
        ..both[0]
    };
    deal(&mut g, &[foe_hit]);
    assert_eq!(g.object_view(ward).damage, 0);
    assert_eq!(g.counter_count(ward, CounterKind::PlusOne), 2);
    deal(
        &mut g,
        &[DamageEvent {
            combat: false,
            ..both[0]
        }],
    );
    assert_eq!(g.object_view(ward).damage, 0);
    assert_eq!(g.counter_count(ward, CounterKind::PlusOne), 1);
    deal(
        &mut g,
        &[DamageEvent {
            amount: 1,
            ..both[0]
        }],
    );
    assert_eq!(g.object_view(ward).damage, 1);
    assert_eq!(g.counter_count(ward, CounterKind::PlusOne), 0);
    deal(
        &mut g,
        &[DamageEvent {
            amount: 1,
            combat: false,
            ..both[0]
        }],
    );
    assert_eq!(g.object_view(ward).damage, 2);
}

#[test]
fn champion_or_shield_prevents_both_simultaneous_hits_without_spending_the_other_counter() {
    let mut game = scenario(P0);
    let champion = put(&mut game, P1, "Undergrowth Champion", Zone::Battlefield);
    game.add_counter(champion, CounterKind::PlusOne, 1);
    game.add_counter(champion, CounterKind::Shield, 1);
    let hits = ["Bear Cub", "Grizzly Bears"].map(|name| {
        let dealer = put(&mut game, P0, name, Zone::Battlefield);
        DamageEvent {
            source: game.damage_source(dealer),
            target: Target::Card(champion),
            amount: 2,
            combat: true,
            preventable: true,
        }
    });
    game.apply_damage_batch(&hits);
    game.advance_replacements(false);
    if let Some(order) = game
        .legal_actions()
        .into_iter()
        .find(|action| matches!(action, Action::ChooseDamageEvent { .. }))
    {
        act(&mut game, order);
    }
    assert_eq!(game.actor(), Some(P1));
    let source = game.object_ref(champion);
    let champion_first = Action::ChooseReplacement { source, ability: 0 };
    let shield_first = Action::ChooseDamagePrevention {
        source,
        prevention: DamagePreventionKind::ShieldCounter,
    };
    for (action, plus_one, shields) in [(champion_first, 0, 1), (shield_first, 1, 0)] {
        let mut selected = game.clone();
        branch(&mut selected, action);
        assert_eq!(selected.state.pending, Pending::Priority);
        assert_eq!(selected.object_view(champion).damage, 0);
        assert_eq!(
            selected.counter_count(champion, CounterKind::PlusOne),
            plus_one
        );
        assert_eq!(
            selected.counter_count(champion, CounterKind::Shield),
            shields
        );
    }
}

#[test]
fn champion_prevents_simultaneous_damage_only_from_sources_whose_damage_can_be_prevented() {
    let bypass = Card::from_name("Bear Cub").unwrap();
    let _rules = fixture_rules::activate(&[(bypass, &BYPASS)]);
    let mut game = scenario(P0);
    let earlier = put(&mut game, P0, "Undergrowth Champion", Zone::Battlefield);
    game.add_counter(earlier, CounterKind::PlusOne, 1);
    let champion = put(&mut game, P1, "Undergrowth Champion", Zone::Battlefield);
    game.add_counter(champion, CounterKind::PlusOne, 1);
    game.add_counter(champion, CounterKind::Shield, 1);
    let legal = put(&mut game, P1, "Grizzly Bears", Zone::Battlefield);
    let unpreventable = spawn(&mut game, P0, bypass, Zone::Battlefield);
    // The active player's hit resolves first and builds the slot index before
    // the defending player orders the two different prevention classes.
    let hits = [
        (legal, earlier, 2),
        (legal, champion, 2),
        (unpreventable, champion, 1),
    ]
    .map(|(dealer, recipient, amount)| DamageEvent {
        source: game.damage_source(dealer),
        target: Target::Card(recipient),
        amount,
        combat: true,
        preventable: true,
    });
    game.apply_damage_batch(&hits);
    game.advance_replacements(false);
    let source = game.object_ref(champion);
    for index in [1, 2] {
        let mut ordered = game.clone();
        act(&mut ordered, Action::ChooseDamageEvent { index });
        act(
            &mut ordered,
            Action::ChooseReplacement { source, ability: 0 },
        );
        assert_eq!(ordered.state.pending, Pending::Priority);
        assert_eq!(ordered.object_view(earlier).damage, 0);
        assert_eq!(ordered.counter_count(earlier, CounterKind::PlusOne), 0);
        assert_eq!(ordered.object_view(champion).damage, 1);
        // Both effects' extra counter removals still apply to unpreventable damage.
        assert_eq!(ordered.counter_count(champion, CounterKind::PlusOne), 0);
        assert_eq!(ordered.counter_count(champion, CounterKind::Shield), 0);
    }
}

#[test]
fn simultaneous_champion_prevention_visits_only_each_recipients_hits() {
    for width in [64, 128] {
        let mut game = scenario(P0);
        let dealers = ["Bear Cub", "Grizzly Bears"].map(|name| {
            let dealer = put(&mut game, P0, name, Zone::Battlefield);
            game.damage_source(dealer)
        });
        let champions: Vec<_> = (0..width)
            .map(|_| {
                let champion = put(&mut game, P1, "Undergrowth Champion", Zone::Battlefield);
                game.add_counter(champion, CounterKind::PlusOne, 1);
                champion
            })
            .collect();
        let mut hits = Vec::new();
        for source in dealers {
            for &champion in &champions {
                hits.push(DamageEvent {
                    source,
                    target: Target::Card(champion),
                    amount: 2,
                    combat: true,
                    preventable: true,
                });
            }
        }
        Game::take_damage_redirection_suffix_rows();
        Game::take_damage_prohibition_provider_rows();
        deal(&mut game, &hits);
        let providers = Game::take_damage_prohibition_provider_rows();
        assert!(
            providers <= 8 * width,
            "{providers} prohibition provider rows for {width} Champions"
        );
        let rows = Game::take_damage_redirection_suffix_rows();
        assert!(
            rows <= 6 * width,
            "{rows} recipient rows for {width} Champions"
        );
        assert!(champions.iter().all(|&id| {
            game.object_view(id).damage == 0 && game.counter_count(id, CounterKind::PlusOne) == 0
        }));
    }
}

#[test]
fn recipient_color_checks_follow_redirection_and_only_positive_damage() {
    const CONDITIONAL: CardRules = CardRules {
        effect: Effect::Spell(
            one(TargetRule::Any),
            &[
                Instruction::Damage {
                    amount: AmountValue::Fixed(4),
                    mode: DamageMode::Record(DamageRecord::Permanents),
                },
                Instruction::IfDealtDamageToPermanentWithoutColor {
                    color: ChoiceColor::Red,
                    skip: 1,
                },
                Instruction::gain_life(1),
            ],
        ),
        ..CardRules::EMPTY
    };
    const REDIRECT: ReplacementSpec = ReplacementSpec::RedirectControlledDamageToSource;
    const INTERCEPT: CardRules = CardRules {
        effect: Effect::Creature(3, 3),
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::Replacement(0, REDIRECT)],
        }],
        ..CardRules::EMPTY
    };
    let _rules =
        fixture_rules::activate(&[(Card::Shock, &CONDITIONAL), (Card::HillGiant, &INTERCEPT)]);
    for (shield, redirect, life) in [(false, false, 21), (true, false, 20), (false, true, 20)] {
        let mut g = scenario(P0);
        let original = put(&mut g, P1, "Grizzly Bears", Zone::Battlefield);
        if shield {
            g.add_counter(original, CounterKind::Shield, 1);
        }
        if redirect {
            put(&mut g, P1, "Hill Giant", Zone::Battlefield);
        }
        let spell = put(&mut g, P0, "Shock", Zone::Hand);
        cast(&mut g, spell, Some(Target::Card(original)));
        settle(&mut g);
        assert_eq!(g.state.players[0].life, life);
        assert_eq!(
            g.object_view(original).zone,
            if shield || redirect {
                Zone::Battlefield
            } else {
                Zone::Graveyard
            }
        );
    }
}

#[test]
fn damage_to_either_player_counts_from_the_exact_source_or_a_controlled_spell() {
    const WATCHER: CardRules = CardRules {
        effect: Effect::Creature(3, 3),
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::PlayerDamaged {
                subject: DamageSubject::SourceOrControlledInstantSorcerySpell,
                combat_only: false,
                opponent_only: false,
                one_or_more: false,
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::gain_life(1)],
        }],
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &WATCHER)]);
    for active in [P0, P1] {
        let mut g = scenario(active);
        let watcher = put(&mut g, P0, "Hill Giant", Zone::Battlefield);
        let other = put(&mut g, P0, "Grizzly Bears", Zone::Battlefield);
        let spell = put(&mut g, active, "Shock", Zone::Hand);
        cast(&mut g, spell, Some(Target::Player(P0)));
        settle(&mut g);
        let after = if active == P0 { 19 } else { 18 };
        assert_eq!(g.state.players[0].life, after);
        for (dealer, want) in [(other, after), (watcher, after + 1)] {
            let hit = DamageEvent {
                source: g.damage_source(dealer),
                target: Target::Player(P1),
                amount: 1,
                combat: false,
                preventable: true,
            };
            deal(&mut g, &[hit]);
            settle(&mut g);
            assert_eq!(g.state.players[0].life, want);
        }
    }
}

#[test]
fn seven_red_overrides_the_division_but_a_lower_payment_keeps_every_share() {
    const DIVIDE: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec {
                min: 1,
                max: 3,
                rule: TargetRule::Any,
            }),
            &[
                Instruction::IfAmountAtLeast {
                    value: AmountValue::ManaSpentOfColor(ChoiceColor::Red),
                    minimum: 7,
                    skip: 2,
                },
                Instruction::DamageAllTargetsScaled(AmountValue::Fixed(7)),
                Instruction::Skip(1),
                Instruction::DamageDivided {
                    total: AmountValue::Fixed(7),
                    remember_creatures: false,
                },
            ],
        ),
        ..CardRules::EMPTY
    };
    const BONUS: ReplacementSpec = ReplacementSpec::ControlledColorOrKindDamageToOpponentPlus {
        colors: 8,
        kinds: 0,
        amount: 2,
    };
    const BOOSTER: CardRules = CardRules {
        effect: Effect::Creature(3, 3),
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::Replacement(0, BONUS)],
        }],
        ..CardRules::EMPTY
    };
    const COPY: CardRules = CardRules {
        effect: Effect::Spell(
            one(TargetRule::SPELL),
            &[Instruction::CopyTargetSpell {
                group: 0,
                retarget: false,
                exceptions: CopyExceptions::NONE,
            }],
        ),
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[
        (Card::from_name("Brass's Bounty").unwrap(), &DIVIDE),
        (Card::HillGiant, &BOOSTER),
        (Card::from_name("Negate").unwrap(), &COPY),
    ]);
    let mut root = scenario(P0);
    put(&mut root, P0, "Hill Giant", Zone::Battlefield);
    let card = put(&mut root, P0, "Brass's Bounty", Zone::Hand);
    let victim = put(&mut root, P1, "Grizzly Bears", Zone::Battlefield);
    let duplicate = put(&mut root, P0, "Negate", Zone::Hand);
    act(&mut root, Action::AnnounceCast { card });
    reject(&mut root, Action::FinishTargets);
    for player in [P0, P1] {
        let aim = Action::ChooseTarget {
            target: Target::Player(player),
        };
        act(&mut root, aim.clone());
        reject(&mut root, aim);
    }
    // Losing a target does not cause the other recipients to absorb its share.
    let mut stale = root.clone();
    act(
        &mut stale,
        Action::ChooseTarget {
            target: Target::Card(victim),
        },
    );
    if stale.legal_actions().contains(&Action::FinishTargets) {
        act(&mut stale, Action::FinishTargets);
    }
    for amount in [2, 3, 2] {
        act(&mut stale, Action::AllocateTargetAmount { amount });
    }
    act(
        &mut stale,
        Action::PayCosts {
            payment: [0, 0, 0, 6, 0, 1],
        },
    );
    stale.move_object(victim, Zone::Exile);
    stale.move_object(victim, Zone::Battlefield);
    settle(&mut stale);
    assert_eq!(
        [stale.state.players[0].life, stale.state.players[1].life],
        [18, 15]
    );
    assert_eq!(stale.object_view(victim).damage, 0);
    assert_eq!(stale.object_view(victim).zone, Zone::Battlefield);
    act(&mut root, Action::FinishTargets);
    for amount in [0, 7] {
        reject(&mut root, Action::AllocateTargetAmount { amount });
    }
    for amount in [2, 5] {
        branch(&mut root, Action::AllocateTargetAmount { amount });
    }
    for (red, life) in [(6, [18, 13]), (7, [13, 11])] {
        let mut g = root.clone();
        branch(
            &mut g,
            Action::PayCosts {
                payment: [0, 0, 0, red, 0, 7 - red],
            },
        );
        settle(&mut g);
        assert_eq!([g.state.players[0].life, g.state.players[1].life], life);
    }
    // Copies inherit the announced shares, but no mana was spent on the copy.
    act(
        &mut root,
        Action::PayCosts {
            payment: [0, 0, 0, 7, 0, 0],
        },
    );
    cast(&mut root, duplicate, Some(Target::Spell(card)));
    for _ in 0..4 {
        branch(&mut root, Action::Pass);
    }
    assert_eq!(
        [root.state.players[0].life, root.state.players[1].life],
        [18, 13]
    );
    settle(&mut root);
    assert_eq!(
        [root.state.players[0].life, root.state.players[1].life],
        [11, 4]
    );
}

#[test]
fn prevention_can_continue_at_zero_when_removal_is_not_a_condition() {
    const PREVENT: ReplacementSpec =
        ReplacementSpec::PreventSelfDamageAndRemoveCounterIfPresent(CounterKind::PlusOne);
    const PERMANENT: CardRules = CardRules {
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::Replacement(0, PREVENT)],
        }],
        ..WARD
    };
    let _scope = fixture_rules::activate(&[(Card::HillGiant, &PERMANENT)]);
    let mut g = scenario(P0);
    let unit = put(&mut g, P1, "Hill Giant", Zone::Battlefield);
    let source = put(&mut g, P0, "Grizzly Bears", Zone::Battlefield);
    let hit = DamageEvent {
        source: g.damage_source(source),
        target: Target::Card(unit),
        amount: 2,
        combat: false,
        preventable: true,
    };
    g.add_counter(unit, CounterKind::PlusOne, 1);
    deal(&mut g, &[hit, hit]);
    assert_eq!(g.counter_count(unit, CounterKind::PlusOne), 0);
    assert_eq!(g.object_view(unit).damage, 0);
    deal(&mut g, &[hit]);
    assert_eq!(g.object_view(unit).damage, 0);
    deal(
        &mut g,
        &[DamageEvent {
            preventable: false,
            ..hit
        }],
    );
    assert_eq!(g.object_view(unit).damage, 2);
}
