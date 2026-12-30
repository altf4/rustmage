pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::FIRST_STRIKE,
    activated: &[ActivatedAbility {
        guard: ActivationGuard::Boast,
        ..ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Red])),
            &[Instruction::grow(Subject::Source, 2, 0)],
        )
    }],
    ..CardRules::EMPTY
};
