pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Red])),
            &[Instruction::grow(Subject::Source, 1, -1)],
        ),
        ActivatedAbility::unearth(ManaCost::with_symbols(2, &[ChoiceColor::Black])),
    ],
    ..CardRules::EMPTY
};
