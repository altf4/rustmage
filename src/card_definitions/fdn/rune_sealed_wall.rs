pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 6),
    activated: &[ActivatedAbility::tap(&[Instruction::surveil(1)])],
    keywords: Keywords::DEFENDER,
    ..CardRules::EMPTY
};
