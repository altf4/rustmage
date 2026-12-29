const TAP_AND_SACRIFICE: ActivationCost = ActivationCost {
    tap: true,
    sacrifice: true,
    ..ActivationCost::mana(ManaCost::ZERO)
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::battlefield(
                ActivationCost {
                    colored: [1, 0, 0, 0, 0, 0],
                    ..TAP_AND_SACRIFICE
                },
                TargetPlan::up_to(1, TargetRule::CREATURE),
                &[
                    Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 1),
                    Instruction::draw(1),
                ],
            )
        },
        ActivatedAbility::untargeted(
            ActivationCost {
                generic: 2,
                ..TAP_AND_SACRIFICE
            },
            &[Instruction::gain_life(3), Instruction::draw(1)],
        ),
    ],
    ..CardRules::EMPTY
};
