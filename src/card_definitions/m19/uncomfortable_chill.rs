pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::grow_creatures(CreatureSet::OPPONENTS, -2, 0),
            Instruction::draw(1),
        ],
    ),
    ..CardRules::EMPTY
};
