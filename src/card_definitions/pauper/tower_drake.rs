pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    keywords: Keywords::FLYING,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::WHITE),
        &[Instruction::grow(Subject::Source, 0, 1)],
    )],
    ..CardRules::EMPTY
};
