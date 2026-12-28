pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::grow_creatures(CreatureSet::ALL, -2, -2),
            Instruction::ExileAllCreatureDeathsThisTurn,
        ],
    ),
    ..CardRules::EMPTY
};
