pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::PreventAllCreatureDamageThisTurn,
            Instruction::grant_creatures(CreatureSet::YOURS, Keywords::HEXPROOF),
        ],
    ),
    ..CardRules::EMPTY
};
