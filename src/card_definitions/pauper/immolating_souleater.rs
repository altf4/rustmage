pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Red])),
        &[
            Instruction::PhyrexianActivationCost(ChoiceColor::Red),
            Instruction::grow(Subject::Source, 1, 0),
        ],
    )],
    ..CardRules::EMPTY
};
