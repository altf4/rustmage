pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(5, &[ChoiceColor::Green])),
        &[Instruction::grow(Subject::Source, 4, 4)],
    )],
    ..CardRules::EMPTY
};
