pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    keywords: Keywords::FLYING,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::Black])),
        &[Instruction::grow(Subject::Source, 2, 2)],
    )],
    ..CardRules::EMPTY
};
