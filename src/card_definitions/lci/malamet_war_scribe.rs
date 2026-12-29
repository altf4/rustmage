pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    triggers: &[TriggeredAbility::enters(&[Instruction::grow_group(
        BattlefieldGroup::YOUR_CREATURES,
        2,
        1,
    )])],
    ..CardRules::EMPTY
};
