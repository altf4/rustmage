pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: TargetPlan::NONE,
        program: &[Instruction::grow_creatures(
            CreatureSet::Matching(&[CreatureFilter {
                other: true,
                attacking: true,
                ..CreatureFilter::ANY
            }]),
            1,
            0,
        )],
    }],
    ..CardRules::EMPTY
};
