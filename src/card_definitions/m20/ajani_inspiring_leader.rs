const LOYALTY: ActivatedAbility = ActivatedAbility {
    sorcery: true,
    ..ActivatedAbility::untargeted(ActivationCost::ZERO, &[])
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 5,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility {
            cost: ActivationCost::loyalty(2),
            targets: TargetPlan::up_to(1, TargetRule::CREATURE),
            program: &[
                Instruction::gain_life(2),
                Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 2),
            ],
            ..LOYALTY
        },
        ActivatedAbility {
            cost: ActivationCost::loyalty(-3),
            targets: one(TargetRule::CREATURE),
            program: &[
                Instruction::EXILE,
                Instruction::GainLife(PlayerSet::TargetController, AmountValue::Fixed(2)),
            ],
            ..LOYALTY
        },
        ActivatedAbility {
            cost: ActivationCost::loyalty(-10),

            program: &[Instruction::grant_group(
                BattlefieldGroup::YOUR_CREATURES,
                Keywords::FLYING.union(Keywords::DOUBLE_STRIKE),
            )],
            ..LOYALTY
        },
    ],
    ..CardRules::EMPTY
};
