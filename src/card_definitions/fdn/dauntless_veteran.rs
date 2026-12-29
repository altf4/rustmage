pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::attacks(&[Instruction::grow_group(
        BattlefieldGroup::YOUR_CREATURES,
        1,
        1,
    )])],
    ..CardRules::EMPTY
};
