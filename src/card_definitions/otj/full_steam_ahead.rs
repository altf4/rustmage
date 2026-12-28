pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::grow_creatures(CreatureSet::YOURS, 2, 2),
            Instruction::GrantCreatureKeywordAbilities {
                filter: CreatureFilter::YOURS,
                keywords: Keywords::TRAMPLE.union(Keywords::MAX_ONE_BLOCKER),
            },
        ],
    ),
    ..CardRules::EMPTY
};
