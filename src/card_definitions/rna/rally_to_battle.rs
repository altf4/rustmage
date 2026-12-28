pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::grow_creatures(CreatureSet::YOURS, 1, 3),
            Instruction::UntapPlayerCreatures(PlayerSet::Controller),
        ],
    ),
    ..CardRules::EMPTY
};
