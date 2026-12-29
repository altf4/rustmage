pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Red])),
            &[Instruction::grow(Subject::Source, 1, 0)],
        ),
        ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::White])),
            &[Instruction::grow(Subject::Source, 0, 1)],
        ),
    ],
    ..CardRules::EMPTY
};
