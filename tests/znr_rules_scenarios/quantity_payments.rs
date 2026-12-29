//! Quantities paid during activation, optional colored payments, and divided spell damage.

use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules, one};
use rustmage_core::{cards::*, engine::*};

const ZERO: Mana = [0; 6];
const BLUE: Mana = [0, 1, 0, 0, 0, 0];
const RED: Mana = [0, 0, 0, 1, 0, 0];
const TWO_RED: Mana = [0, 0, 0, 2, 0, 0];
const TWO_COLORLESS: Mana = [0, 0, 0, 0, 0, 2];

const TAP_ABILITY: ActivatedAbility = ActivatedAbility {
    exhaust: false,
    guard: ActivationGuard::Always,
    origin: ActivationOrigin::Battlefield,
    cycling: false,
    cost: ActivationCost {
        tap: true,
        ..ActivationCost::ZERO
    },
    targets: TargetPlan::NONE,
    program: &[],
    sorcery: false,
    once_per_turn: false,
};
const REMOVE_CHARGE: Instruction = Instruction::AllSourceCounterCost {
    kind: CounterKind::Charge,
};
const AMULET: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            generic: 2,
            mana_component: true,
            ..TAP_ABILITY.cost
        },
        targets: one(TargetRule::CREATURE),
        program: &[
            REMOVE_CHARGE,
            Instruction::Damage {
                amount: AmountValue::PaidSourceCounterQuantity(CounterKind::Charge),
                mode: DamageMode::Normal,
            },
        ],
        ..TAP_ABILITY
    }],
    ..CardRules::EMPTY
};
const CHARGE_GATED_MANA: ActivatedAbility = ActivatedAbility {
    guard: ActivationGuard::SourceCounterExactly {
        kind: CounterKind::Charge,
        amount: 0,
    },
    cost: ActivationCost {
        colored: RED,
        mana_component: true,
        ..ActivationCost::ZERO
    },
    program: &[Instruction::AddMana(ManaProduction::Fixed(BLUE))],
    ..TAP_ABILITY
};
const COUNTER_MANA: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility {
            program: &[
                REMOVE_CHARGE,
                Instruction::AddMana(ManaProduction::Fixed(RED)),
            ],
            ..TAP_ABILITY
        },
        CHARGE_GATED_MANA,
    ],
    ..CardRules::EMPTY
};
const ORDINARY_MANA: CardRules = CardRules {
    activated: &[
        ActivatedAbility {
            program: &[Instruction::AddMana(ManaProduction::Fixed(RED))],
            ..TAP_ABILITY
        },
        CHARGE_GATED_MANA,
    ],
    ..COUNTER_MANA
};
const RESTRICTED_RED: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        program: &[Instruction::AddMana(ManaProduction::Tagged {
            production: &ManaProduction::Fixed(RED),
            quality: &ManaQuality {
                restriction: ManaRestriction::ArtifactSpell,
                spell_bonus: ManaSpellBonus::None,
                retention: ManaRetention::Step,
            },
        })],
        ..TAP_ABILITY
    }],
    ..CardRules::EMPTY
};
const TYRANT: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfDies,
            targets: TargetPlan::NONE,
            program: &[Instruction::MayPayColoredUnitsReflexive {
                ability: 1,
                color: ChoiceColor::Red,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: one(TargetRule::Any),
            program: &[Instruction::Damage {
                amount: AmountValue::ChosenX,
                mode: DamageMode::Normal,
            }],
        },
    ],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::RetainManaColor(ChoiceColor::Red)],
    }],
    ..CardRules::EMPTY
};
const LARGE_CREATURE: CardRules = CardRules {
    effect: Effect::Creature(1, 20),
    ..CardRules::EMPTY
};
const SMASHING: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            rule: TargetRule::permanent(1 | PLANESWALKER_KIND, TargetRelation::Any),
            min: 0,
            max: 2,
        }),
        &[Instruction::DamageDivided {
            total: AmountValue::ChosenXWithThresholdMultiplier {
                minimum: 6,
                factor: 2,
            },
            remember_creatures: false,
        }],
    ),
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

fn named(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

fn activate_mana(card: CardId, ability: u16, payment: Mana, production: Mana) -> Action {
    Action::ActivateMana {
        card,
        ability,
        counter_payment: Counters::default(),
        payment,
        production,
    }
}

fn apply_through_both_interfaces(game: &mut Game, action: Action) {
    let p = game.actor().unwrap();
    let before = game.snapshot();
    let revision = game.revision();
    let ordinal = game
        .legal_actions()
        .iter()
        .position(|candidate| candidate == &action)
        .unwrap();
    let mut indexed = game.clone();
    indexed.apply_index(p, revision, ordinal).unwrap();
    act(game, action.clone());
    assert_eq!(game.snapshot(), indexed.snapshot());
    indexed.restore(&before).unwrap();
    assert_eq!(
        indexed.apply_index(p, revision, ordinal),
        Err(Error::StaleRevision)
    );
    act(&mut indexed, action);
    assert_eq!(game.snapshot(), indexed.snapshot());
}

#[test]
fn all_matching_counters_are_paid_at_funding_and_zero_is_a_paid_receipt() {
    let rock = named("Short Bow");
    let _rules = fixture_rules::activate(&[(rock, &AMULET), (Card::HillGiant, &LARGE_CREATURE)]);
    let p = Player::P0;
    for charge in [0, 4] {
        let mut game = scenario(p);
        let source = spawn(&mut game, p, rock, Zone::Battlefield);
        let victim = spawn(&mut game, p.other(), Card::HillGiant, Zone::Battlefield);
        game.add_counter(source, CounterKind::Quest, 2);
        game.state.players[p.index()].mana = TWO_COLORLESS;
        let announce = Action::AnnounceActivate {
            card: source,
            ability: 0,
            counter_payment: Counters::default(),
        };
        let mut unfunded = game.clone();
        unfunded.state.players[p.index()].mana = ZERO;
        reject(&mut unfunded, announce.clone());
        act(&mut game, announce);
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Player(p.other()),
            },
        );
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(victim),
            },
        );
        if charge != 0 {
            game.add_counter(source, CounterKind::Charge, charge);
        }
        reject(&mut game, Action::PayCosts { payment: ZERO });
        assert_eq!(game.counter_count(source, CounterKind::Charge), charge);
        assert!(!game.object_view(source).tapped);
        apply_through_both_interfaces(
            &mut game,
            Action::PayCosts {
                payment: TWO_COLORLESS,
            },
        );
        assert!(game.object_view(source).tapped);
        assert_eq!(game.counter_count(source, CounterKind::Charge), 0);
        assert_eq!(game.counter_count(source, CounterKind::Quest), 2);
        assert_eq!(
            game.state.stack.last().unwrap().source_counter_payment,
            Some(SourceCounterPaymentView {
                kind: CounterKind::Charge,
                amount: charge,
                paid: true,
            })
        );
        game.add_counter(source, CounterKind::Charge, 1);
        game.move_object(source, Zone::Graveyard);
        settle(&mut game);
        assert_eq!(
            game.state.objects[victim as usize].damage,
            i128::from(charge)
        );
    }
}

#[test]
fn a_manual_color_conversion_sees_the_live_counter_removal() {
    let rock = named("Short Bow");
    let p = Player::P1;
    for (rules, payable) in [(&COUNTER_MANA, true), (&ORDINARY_MANA, false)] {
        let _rules = fixture_rules::activate(&[(rock, rules)]);
        let mut game = scenario(p);
        let source = spawn(&mut game, p, rock, Zone::Battlefield);
        let spell = put(&mut game, p, "Opt", Zone::Hand);
        game.add_counter(source, CounterKind::Charge, 2);
        game.state.players[p.index()].mana = ZERO;
        let announce = Action::AnnounceCast { card: spell };
        reject(&mut game, announce.clone());
        let produce = |ability, production| Action::AnnounceMana {
            card: source,
            ability,
            counter_payment: Counters::default(),
            production,
        };
        reject(&mut game, produce(1, BLUE));
        act(&mut game, produce(0, RED));
        pay(&mut game);
        if !payable {
            assert_eq!(game.counter_count(source, CounterKind::Charge), 2);
            reject(&mut game, produce(1, BLUE));
            reject(&mut game, announce);
            continue;
        }
        assert_eq!(game.counter_count(source, CounterKind::Charge), 0);
        act(&mut game, produce(1, BLUE));
        pay(&mut game);
        act(&mut game, announce);
        pay(&mut game);
        assert_eq!(game.state.players[p.index()].mana, ZERO);
        assert_eq!(game.object_view(spell).zone, Zone::Stack);
    }
}

#[test]
fn retained_red_keeps_its_restriction_and_exact_payment_can_be_zero() {
    let rock = named("Short Bow");
    let _rules = fixture_rules::activate(&[(rock, &RESTRICTED_RED), (Card::HillGiant, &TYRANT)]);
    let p = Player::P1;
    let mut game = scenario(p);
    let source = spawn(&mut game, p, Card::HillGiant, Zone::Battlefield);
    let rock = spawn(&mut game, p, rock, Zone::Battlefield);
    game.state.players[p.index()].mana = [0, 1, 0, 2, 0, 0];
    act(&mut game, activate_mana(rock, 0, ZERO, RED));
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert_eq!(game.state.players[p.index()].mana, [0, 0, 0, 3, 0, 0]);
    let retained = game.observe(p).mana_lots;
    assert_eq!(retained.len(), 1);
    assert_eq!(retained[0].restriction, ManaRestrictionView::ArtifactSpell);

    game.move_object(source, Zone::Graveyard);
    game.prepare_triggers();
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert_eq!(
        game.x_choice().unwrap().intervals,
        vec![XInterval {
            minimum: 0,
            maximum: 2,
        }]
    );
    reject(&mut game, Action::ChooseX { value: 3 });
    let mut decline = game.clone();
    act(&mut decline, Action::DeclineResolutionMana);
    assert_eq!(decline.state.pending, Pending::Priority);
    assert!(decline.state.stack.is_empty());

    let mut late_decline = game.clone();
    act(&mut late_decline, Action::ChooseX { value: 2 });
    act(&mut late_decline, Action::DeclineResolutionMana);
    assert_eq!(
        decline.state.players[p.index()].mana,
        late_decline.state.players[p.index()].mana
    );
    assert!(late_decline.state.stack.is_empty());
    for (count, payment) in [(0, ZERO), (2, TWO_RED)] {
        let mut branch = game.clone();
        act(&mut branch, Action::ChooseX { value: count });
        reject(&mut branch, Action::PayResolutionMana { payment: BLUE });
        apply_through_both_interfaces(&mut branch, Action::PayResolutionMana { payment });
        assert_eq!(branch.actor(), Some(p));
        act(
            &mut branch,
            Action::ChooseTarget {
                target: Target::Player(p.other()),
            },
        );
        assert_eq!(branch.state.stack.last().unwrap().x, Some(count));
        settle(&mut branch);
        assert_eq!(
            branch.observe(p).players[p.other().index()].life,
            STARTING_LIFE - i128::from(count)
        );
        assert_eq!(branch.state.players[p.index()].mana[3], 3 - count);
        assert_eq!(branch.observe(p).mana_lots, retained);
    }
}

#[test]
fn divided_damage_doubles_at_six_and_keeps_only_the_survivors_announced_share() {
    let spell = named("Light Up the Night");
    let _rules = fixture_rules::activate(&[(spell, &SMASHING), (Card::HillGiant, &LARGE_CREATURE)]);
    let p = Player::P0;
    for (x, total) in [(5, 5), (6, 12)] {
        let mut game = scenario(p);
        let spell = spawn(&mut game, p, spell, Zone::Hand);
        let first = spawn(&mut game, p, Card::HillGiant, Zone::Battlefield);
        let second = spawn(&mut game, p.other(), Card::HillGiant, Zone::Battlefield);
        act(&mut game, Action::AnnounceCast { card: spell });
        act(&mut game, Action::ChooseX { value: x });
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Player(p.other()),
            },
        );
        for target in [first, second] {
            act(
                &mut game,
                Action::ChooseTarget {
                    target: Target::Card(target),
                },
            );
        }
        if game.legal_actions().contains(&Action::FinishTargets) {
            act(&mut game, Action::FinishTargets);
        }
        let share = game.observe(p).target_amount.unwrap();
        assert_eq!(
            (share.minimum, share.maximum, share.remaining),
            (1, total - 1, total)
        );
        reject(&mut game, Action::AllocateTargetAmount { amount: 0 });
        reject(&mut game, Action::AllocateTargetAmount { amount: total });
        apply_through_both_interfaces(&mut game, Action::AllocateTargetAmount { amount: 2 });
        act(
            &mut game,
            Action::AllocateTargetAmount { amount: total - 2 },
        );
        pay(&mut game);
        game.move_object(first, Zone::Exile);
        settle(&mut game);
        assert_eq!(
            game.state.objects[second as usize].damage,
            i128::from(total - 2)
        );
    }

    let mut zero = scenario(p);
    let spell = spawn(&mut zero, p, spell, Zone::Hand);
    let target = spawn(&mut zero, p.other(), Card::HillGiant, Zone::Battlefield);
    act(&mut zero, Action::AnnounceCast { card: spell });
    act(&mut zero, Action::ChooseX { value: 0 });
    reject(
        &mut zero,
        Action::ChooseTarget {
            target: Target::Card(target),
        },
    );
    if zero.legal_actions().contains(&Action::FinishTargets) {
        act(&mut zero, Action::FinishTargets);
    }
    pay(&mut zero);
    settle(&mut zero);
    assert_eq!(zero.state.objects[target as usize].damage, 0);
}

const KI: Instruction = Instruction::SourceCounterCost {
    kind: CounterKind::Ki,
};
const KINDS: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility {
            targets: one(TargetRule::ManaValueAtMost {
                base: &TargetRule::CREATURE,
                amount: AmountValue::PaidSourceCounterQuantity(CounterKind::Ki),
                maximum: None,
            }),
            program: &[KI, Instruction::RETURN_TO_HAND],
            ..TAP_ABILITY
        },
        ActivatedAbility {
            targets: TargetPlan::Single(TargetSpec {
                rule: TargetRule::CREATURE,
                min: 0,
                max: usize::MAX,
            }),
            program: &[
                KI,
                Instruction::TargetsExactlyX,
                Instruction::Tap(Subject::Targets),
            ],
            cost: ActivationCost {
                generic: 1,
                mana_component: true,
                ..ActivationCost::ZERO
            },
            ..TAP_ABILITY
        },
    ],
    ..CardRules::EMPTY
};
#[test]
fn ki_counter_declarations_respect_the_cheapest_current_target() {
    let _scope = fixture_rules::activate(&[(named("Short Bow"), &KINDS)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let card = put(&mut g, p, "Short Bow", Zone::Battlefield);
    let big = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let small = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    let start = Action::AnnounceActivate {
        card,
        ability: 0,
        counter_payment: Counters::default(),
    };
    g.add_counter(card, CounterKind::Ki, 1);
    reject(&mut g, start.clone());
    g.add_counter(card, CounterKind::Ki, 100);
    apply_through_both_interfaces(&mut g, start);
    let domain = g.source_counter_choice().unwrap();
    assert_eq!((domain.minimum, domain.maximum), (2, 101));
    reject(&mut g, Action::ChooseSourceCounterAmount { amount: 1 });
    reject(&mut g, Action::ChooseSourceCounterAmount { amount: 102 });
    apply_through_both_interfaces(&mut g, Action::ChooseSourceCounterAmount { amount: 2 });
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(big),
        },
    );
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(small),
        },
    );
    pay(&mut g);
    assert_eq!(g.counter_count(card, CounterKind::Ki), 99);
    assert!(g.object_view(card).tapped);
    settle(&mut g);
    assert_eq!(g.object_view(small).zone, Zone::Hand);
}
#[test]
fn ki_counter_declarations_require_exactly_as_many_targets_as_counters() {
    let _scope = fixture_rules::activate(&[(named("Short Bow"), &KINDS)]);
    let p = Player::P1;
    let mut g = scenario(p);
    let card = put(&mut g, p, "Short Bow", Zone::Battlefield);
    let a = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let b = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    g.add_counter(card, CounterKind::Ki, 5);
    let start = Action::AnnounceActivate {
        card,
        ability: 1,
        counter_payment: Counters::default(),
    };
    apply_through_both_interfaces(&mut g, start);
    let domain = g.source_counter_choice().unwrap();
    assert_eq!((domain.minimum, domain.maximum), (0, 2));
    let mut zero = g.clone();
    act(&mut zero, Action::ChooseSourceCounterAmount { amount: 0 });
    pay(&mut zero);
    settle(&mut zero);
    assert_eq!(zero.counter_count(card, CounterKind::Ki), 5);
    assert!(!zero.object_view(a).tapped);
    reject(&mut g, Action::ChooseSourceCounterAmount { amount: 3 });
    apply_through_both_interfaces(&mut g, Action::ChooseSourceCounterAmount { amount: 2 });
    let first = Action::ChooseTarget {
        target: Target::Card(a),
    };
    act(&mut g, first.clone());
    reject(&mut g, first);
    reject(&mut g, Action::FinishTargets);
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(b),
        },
    );
    pay(&mut g);
    assert_eq!(g.counter_count(card, CounterKind::Ki), 3);
    settle(&mut g);
    assert!(g.object_view(a).tapped && g.object_view(b).tapped);
    assert!(!g.object_view(card).tapped);
}
