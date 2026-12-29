pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::YOUR_CREATURE),
        &[Instruction::PROTECTION_FROM_COLOR],
    ),
    keywords: Keywords::REBOUND,
    ..CardRules::EMPTY
};
