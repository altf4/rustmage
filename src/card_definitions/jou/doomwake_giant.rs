pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 6),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SELF_OR_YOUR_ENCHANTMENT_ENTERS,
        &[Instruction::grow_group(
            BattlefieldGroup::OPPOSING_CREATURES,
            -1,
            -1,
        )],
    )],
    ..CardRules::EMPTY
};
