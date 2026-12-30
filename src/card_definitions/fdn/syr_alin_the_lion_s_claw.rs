pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility::attacks(&[Instruction::grow_group(
        BattlefieldGroup::YOUR_OTHER_CREATURES,
        1,
        1,
    )])],
    keywords: Keywords::FIRST_STRIKE,
    ..CardRules::EMPTY
};
