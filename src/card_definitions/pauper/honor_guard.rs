pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::WHITE),
        &[Instruction::grow(Subject::Source, 0, 1)],
    )],
    ..CardRules::EMPTY
};
