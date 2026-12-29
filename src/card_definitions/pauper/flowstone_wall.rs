pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 6),
    keywords: Keywords::DEFENDER,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Red])),
        &[Instruction::grow(Subject::Source, 1, -1)],
    )],
    ..CardRules::EMPTY
};
