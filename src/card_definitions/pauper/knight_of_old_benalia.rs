pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::grow_creatures(CreatureSet::OTHER_YOURS, 1, 1)],
    }],
    extras: &CardExtras {
        suspend: Some(SuspendCost {
            time: 5,
            cost: ManaCost {
                generic: 0,
                colored: [1, 0, 0, 0, 0, 0],
            },
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
