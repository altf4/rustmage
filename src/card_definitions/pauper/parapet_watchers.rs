pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            alternatives: &[ManaCost::BLUE],
            ..ActivationCost::mana(ManaCost::WHITE)
        },
        &[Instruction::grow(Subject::Source, 0, 1)],
    )],
    ..CardRules::EMPTY
};
