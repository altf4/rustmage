pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::LANDFALL,
        &[Instruction::grow_group(
            BattlefieldGroup::YOUR_CREATURES,
            1,
            1,
        )],
    )],
    ..CardRules::EMPTY
};
