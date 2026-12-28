pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::DOUBLE_STRIKE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: TargetPlan::NONE,
        program: &[Instruction::grant_creatures(
            CreatureSet::OTHER_YOURS,
            Keywords::DOUBLE_STRIKE,
        )],
    }],
    ..CardRules::EMPTY
};
