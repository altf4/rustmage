pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::grow_creatures(
            CreatureSet::Matching(&[CreatureFilter {
                attacking: true,
                ..CreatureFilter::ANY
            }]),
            1,
            1,
        )],
    ),
    ..CardRules::EMPTY
};
