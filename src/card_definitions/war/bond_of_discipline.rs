pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::TapCreatures(CreatureFilter::OPPONENTS),
            Instruction::grant_creatures(CreatureSet::YOURS, Keywords::LIFELINK),
        ],
    ),
    ..CardRules::EMPTY
};
