pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::exactly(
            2,
            TargetRule::your_permanent(CREATURE_KIND | LAND_KIND | ARTIFACT_KIND),
        ),
        &[Instruction::BlinkImmediatelyUnderController { tapped: false }],
    ),
    ..CardRules::EMPTY
};
