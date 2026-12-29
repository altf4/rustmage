pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::affect_group(
            &[BattlefieldFilter {
                nonland: true,
                ..BattlefieldFilter::OPPONENTS
            }],
            BattlefieldGroupEffect::Destroy,
        )],
    ),
    ..CardRules::EMPTY
};
