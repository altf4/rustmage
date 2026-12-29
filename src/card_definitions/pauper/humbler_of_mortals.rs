pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SELF_OR_YOUR_ENCHANTMENT_ENTERS,
        &[Instruction::grant_group(
            BattlefieldGroup::YOUR_CREATURES,
            Keywords::TRAMPLE,
        )],
    )],
    ..CardRules::EMPTY
};
