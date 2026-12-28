pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::grant_creatures(CreatureSet::YOURS, Keywords::FIRST_STRIKE),
            Instruction::IfKicked { skip: 1 },
            Instruction::grow_creatures(CreatureSet::YOURS, 1, 1),
        ],
    ),
    extras: &CardExtras {
        kicker_cost: Some(ManaCost {
            generic: 0,
            colored: [0, 0, 0, 0, 1, 0],
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
