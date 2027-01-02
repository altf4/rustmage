pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::BLUE),
            &[Instruction::grow(Subject::Source, 1, -1)],
        ),
        ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::BLUE),
            &[Instruction::grow(Subject::Source, -1, 1)],
        ),
    ],
    ..CardRules::EMPTY
};
