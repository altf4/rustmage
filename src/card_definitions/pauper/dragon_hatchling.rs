pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 1),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::RED),
        &[Instruction::grow(Subject::Source, 1, 0)],
    )],
    keywords: Keywords::FLYING,
    ..CardRules::EMPTY
};
