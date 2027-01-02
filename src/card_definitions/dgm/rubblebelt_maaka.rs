pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    activated: &[ActivatedAbility::bloodrush(
        ManaCost::with_symbols(0, &[ChoiceColor::Red]),
        &[Instruction::grow(Subject::Targets, 3, 3)],
    )],
    ..CardRules::EMPTY
};
