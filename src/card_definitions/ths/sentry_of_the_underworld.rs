pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::FLYING.union(Keywords::VIGILANCE),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            life: 3,
            ..ActivationCost::mana(ManaCost::with_symbols(
                0,
                &[ChoiceColor::White, ChoiceColor::Black],
            ))
        },
        &[Instruction::Regenerate(Subject::Source)],
    )],
    ..CardRules::EMPTY
};
