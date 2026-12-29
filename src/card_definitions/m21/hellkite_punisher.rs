pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    keywords: Keywords::FLYING,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Red])),
        &[Instruction::grow(Subject::Source, 1, 0)],
    )],
    ..CardRules::EMPTY
};
