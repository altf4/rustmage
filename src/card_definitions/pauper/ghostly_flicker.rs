pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            rule: TargetRule::your_permanent(19),
            min: 2,
            max: 2,
        }),
        &[Instruction::BlinkImmediatelyUnderController { tapped: false }],
    ),
    ..CardRules::EMPTY
};
