pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::grow_creatures(CreatureSet::YOURS, 1, 1),
            Instruction::UntapPlayerCreatures(PlayerSet::Controller),
        ],
    ),
    ..CardRules::EMPTY
};
