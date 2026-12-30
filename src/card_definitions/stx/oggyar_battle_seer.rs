pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    keywords: Keywords::HASTE,
    activated: &[ActivatedAbility::tap(&[Instruction::scry(1)])],
    ..CardRules::EMPTY
};
