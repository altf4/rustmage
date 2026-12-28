pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::grow_creatures(CreatureSet::YOURS, 1, 1),
            Instruction::grow_creatures(
                CreatureSet::Matching(&[CreatureFilter {
                    subtype: Some("Zombie"),
                    ..CreatureFilter::YOURS
                }]),
                1,
                0,
            ),
        ],
    ),
    ..CardRules::EMPTY
};
