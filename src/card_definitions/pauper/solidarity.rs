pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::grow_creatures(CreatureSet::YOURS, 0, 5)],
    ),
    ..CardRules::EMPTY
};
