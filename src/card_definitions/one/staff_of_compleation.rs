const TAP: ActivatedAbility = ActivatedAbility {
    origin: ActivationOrigin::Battlefield,
    guard: ActivationGuard::Always,
    cost: ActivationCost {
        tap: true,
        ..ActivationCost::ZERO
    },
    targets: TargetPlan::NONE,
    program: &[],
    cycling: false,
    exhaust: false,
    sorcery: false,
    once_per_turn: false,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility {
            cost: ActivationCost {
                life: 1,
                ..TAP.cost
            },
            targets: one(TargetRule::Filtered {
                base: &object(0),
                predicate: &TargetPredicate::OwnedByController,
            }),
            program: &[Instruction::Destroy],
            ..TAP
        },
        ActivatedAbility {
            cost: ActivationCost {
                life: 2,
                ..TAP.cost
            },
            program: &[Instruction::AddMana(ManaProduction::any_color(1))],
            ..TAP
        },
        ActivatedAbility {
            cost: ActivationCost {
                life: 3,
                ..TAP.cost
            },
            program: &[Instruction::Proliferate(AmountValue::Fixed(1))],
            ..TAP
        },
        ActivatedAbility {
            cost: ActivationCost {
                life: 4,
                ..TAP.cost
            },
            program: &[Instruction::Draw(PlayerSet::Controller, 1)],
            ..TAP
        },
        ActivatedAbility {
            cost: ActivationCost {
                generic: 5,
                mana_component: true,
                ..ActivationCost::ZERO
            },
            program: &[Instruction::UntapSource],
            ..TAP
        },
    ],
    ..CardRules::EMPTY
};
