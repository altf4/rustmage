pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::grow_creatures(CreatureSet::YOURS, 2, 1),
            Instruction::GrantColoredCreatures {
                filter: CreatureFilter::YOURS,
                color: ChoiceColor::White,
                keywords: Keywords::FIRST_STRIKE,
            },
        ],
    ),
    ..CardRules::EMPTY
};
