pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Blue])),
        &[Instruction::grow(Subject::Source, 3, -3)],
    )],
    keywords: Keywords::VIGILANCE,
    ..CardRules::EMPTY
};
