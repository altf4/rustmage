pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 7),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Green])),
        &[Instruction::grow(Subject::Source, 1, -2)],
    )],
    ..CardRules::EMPTY
};
