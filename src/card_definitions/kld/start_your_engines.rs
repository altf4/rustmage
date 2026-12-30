pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::AnimatePermanentGroup {
                filters: &[BattlefieldFilter {
                    subtype: Some("Vehicle"),
                    ..BattlefieldFilter::YOURS
                }],
                spec: AnimationSpec::artifact(AnimationDuration::EndOfTurn),
            },
            Instruction::grow_group(BattlefieldGroup::YOUR_CREATURES, 2, 0),
        ],
    ),
    ..CardRules::EMPTY
};
