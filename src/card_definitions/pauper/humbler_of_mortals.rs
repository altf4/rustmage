pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::EnchantmentEntersYou,
        targets: TargetPlan::NONE,
        program: &[Instruction::grant_creatures(
            CreatureSet::YOURS,
            Keywords::TRAMPLE,
        )],
    }],
    ..CardRules::EMPTY
};
