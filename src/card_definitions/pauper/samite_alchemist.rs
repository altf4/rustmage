pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 2),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            tap: true,
            ..ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::White; 2]))
        },
        one(TargetRule::YOUR_CREATURE),
        &[
            Instruction::PreventNextDamageToTarget {
                amount: AmountValue::Fixed(4),
            },
            Instruction::Tap(Subject::Targets),
            Instruction::PreventUntapInYourNextStep(Subject::Targets),
        ],
    )],
    ..CardRules::EMPTY
};
