pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    triggers: &[TriggeredAbility::enters(&[Instruction::grant_group(
        BattlefieldGroup::YOUR_CREATURES,
        Keywords::DOUBLE_STRIKE,
    )])],
    keywords: Keywords::FLYING.union(Keywords::DOUBLE_STRIKE),
    ..CardRules::EMPTY
};
