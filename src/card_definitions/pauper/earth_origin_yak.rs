pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    triggers: &[TriggeredAbility::enters(&[Instruction::grow_group(
        BattlefieldGroup::YOUR_CREATURES,
        1,
        1,
    )])],

    ..CardRules::EMPTY
};
