pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::grant_creatures(
            CreatureSet::Matching(&[CreatureFilter {
                artifact: true,
                ..CreatureFilter::YOURS
            }]),
            Keywords::FLYING,
        )],
    ),
    ..CardRules::EMPTY
};
