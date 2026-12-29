pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            rule: TargetRule::Player {
                opponent_only: false,
            },
            min: 0,
            max: usize::MAX,
        }),
        &[
            Instruction::affect_group(
                &[BattlefieldFilter::CREATURE],
                BattlefieldGroupEffect::Destroy,
            ),
            Instruction::Mill(PlayerSet::Targeted, MillAmount::HalfLibraryRoundedDown),
        ],
    ),
    ..CardRules::EMPTY
};
