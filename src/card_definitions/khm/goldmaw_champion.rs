pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    activated: &[ActivatedAbility {
        guard: ActivationGuard::Boast,
        ..ActivatedAbility::battlefield(
            ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::White])),
            one(TargetRule::CREATURE),
            &[Instruction::Tap(Subject::Targets)],
        )
    }],
    ..CardRules::EMPTY
};
