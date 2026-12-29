pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    extras: &CardExtras {
        activation_generic_reductions: &[(
            0,
            ActivationGenericReduction::Stat {
                value: StatValue::AtLeast {
                    value: &StatValue::ControlledCreaturesWithCounter(CounterKind::PlusOne),
                    minimum: 1,
                },
                multiplier: 2,
            },
        )],
        ..CardExtras::EMPTY
    },
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            tap: true,
            ..ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::White]))
        },
        one(TargetRule::OTHER_CREATURE),
        &[Instruction::Tap(Subject::Targets)],
    )],
    ..CardRules::EMPTY
};
