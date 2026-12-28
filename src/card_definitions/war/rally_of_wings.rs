pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::UntapPlayerCreatures(PlayerSet::Controller),
            Instruction::grow_creatures(
                CreatureSet::Matching(&[CreatureFilter {
                    keyword: Keywords::FLYING,
                    ..CreatureFilter::YOURS
                }]),
                2,
                2,
            ),
        ],
    ),
    ..CardRules::EMPTY
};
