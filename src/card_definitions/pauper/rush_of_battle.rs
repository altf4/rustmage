pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::grow_creatures(CreatureSet::YOURS, 2, 1),
            Instruction::grant_creatures(
                CreatureSet::Matching(&[CreatureFilter {
                    subtype: Some("Warrior"),
                    ..CreatureFilter::YOURS
                }]),
                Keywords::LIFELINK,
            ),
        ],
    ),
    ..CardRules::EMPTY
};
