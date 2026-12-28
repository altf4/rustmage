// Direct typed behavior; complete Oracle body and pinned XMage sources reviewed.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::grow_creatures(CreatureSet::YOURS, 1, 0),
            Instruction::grant_creatures(
                CreatureSet::Matching(&[CreatureFilter {
                    subtype: Some("Kithkin"),
                    ..CreatureFilter::YOURS
                }]),
                Keywords::FIRST_STRIKE,
            ),
        ],
    }],
    ..CardRules::EMPTY
};
