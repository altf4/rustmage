pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::DOUBLE_STRIKE,
    triggers: &[TriggeredAbility::attacks(&[Instruction::grant_group(
        BattlefieldGroup::YOUR_OTHER_CREATURES,
        Keywords::DOUBLE_STRIKE,
    )])],
    ..CardRules::EMPTY
};
