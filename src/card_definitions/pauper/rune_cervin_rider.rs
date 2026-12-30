pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLYING,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            alternatives: &[
                ManaCost::with_symbols(0, &[ChoiceColor::White, ChoiceColor::Green]),
                ManaCost::with_symbols(0, &[ChoiceColor::White; 2]),
            ],
            ..ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Green; 2]))
        },
        &[Instruction::grow(Subject::Source, 1, 1)],
    )],
    ..CardRules::EMPTY
};
