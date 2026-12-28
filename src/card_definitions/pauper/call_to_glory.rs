pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::UntapPlayerCreatures(PlayerSet::Controller),
            Instruction::grow_creatures(
                CreatureSet::Matching(&[CreatureFilter {
                    subtype: Some("Samurai"),
                    ..CreatureFilter::YOURS
                }]),
                1,
                1,
            ),
        ],
    ),
    ..CardRules::EMPTY
};
