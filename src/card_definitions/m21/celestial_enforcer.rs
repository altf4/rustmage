pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    activated: &[ActivatedAbility {
        guard: ActivationGuard::at_least(
            StatValue::ControlledCreatureKeywordCount(Keywords::FLYING),
            1,
        ),
        ..ActivatedAbility::battlefield(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::White]))
            },
            one(TargetRule::CREATURE),
            &[Instruction::Tap(Subject::Targets)],
        )
    }],
    ..CardRules::EMPTY
};
