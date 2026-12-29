pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(generic(4))
            },
            &[Instruction::put_counters(
                Subject::Source,
                CounterKind::Charge,
                1,
            )],
        ),
        ActivatedAbility::untargeted(
            ActivationCost {
                remove: Some((Some(CounterKind::Charge), 3)),
                ..ActivationCost::TAP
            },
            &[Instruction::ExtraTurn {
                power_up_prohibited: false,
            }],
        ),
    ],
    ..CardRules::EMPTY
};
