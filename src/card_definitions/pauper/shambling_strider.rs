pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(
            0,
            &[ChoiceColor::Red, ChoiceColor::Green],
        )),
        &[Instruction::grow(Subject::Source, 1, -1)],
    )],
    ..CardRules::EMPTY
};
