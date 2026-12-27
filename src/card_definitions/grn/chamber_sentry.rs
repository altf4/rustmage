const ABILITY: ActivatedAbility = ActivatedAbility {
    origin: ActivationOrigin::Battlefield,
    guard: ActivationGuard::Always,
    cost: ActivationCost::ZERO,
    targets: TargetPlan::NONE,
    program: &[],
    sorcery: false,
    cycling: false,
    exhaust: false,
    once_per_turn: false,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    activated: &[
        ActivatedAbility {
            cost: ActivationCost {
                mana_component: true,
                tap: true,
                ..ActivationCost::ZERO
            },
            targets: one(TargetRule::Any),
            program: &[
                Instruction::ActivationXWithSourceCounters {
                    kind: CounterKind::PlusOne,
                },
                Instruction::DamageScaled(AmountValue::ChosenX),
            ],
            ..ABILITY
        },
        ActivatedAbility {
            origin: ActivationOrigin::Graveyard,
            cost: ActivationCost {
                colored: [1, 1, 1, 1, 1, 0],
                mana_component: true,
                ..ActivationCost::ZERO
            },
            program: &[Instruction::ReturnSourceToHand(TargetZone::Graveyard)],
            ..ABILITY
        },
    ],
    extras: &CardExtras {
        x_symbols: 1,
        entry_counter_rules: &[EntryCounterRule {
            guard: StepGuard::Always,
            amount: EntryCounterAmount::ColorsSpent,
        }],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
