pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::grow_creatures(CreatureSet::ALL, -1, -1)],
    ),
    ..CardRules::EMPTY
};
