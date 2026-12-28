pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::grant_creatures(
            CreatureSet::YOURS,
            Keywords::HASTE,
        )],
    ),
    ..CardRules::EMPTY
};
