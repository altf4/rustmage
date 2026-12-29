pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(7, &[ChoiceColor::Green])),
        &[Instruction::grow(Subject::Source, 5, 5)],
    )],
    ..CardRules::EMPTY
};
