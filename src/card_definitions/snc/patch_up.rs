pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(
            3,
            TargetRule::Grouped {
                base: &TargetRule::in_your_graveyard(CREATURE_KIND),
                constraint: TargetGroupConstraint::TotalManaValueAtMost(3),
            },
        ),
        &[Instruction::return_targets(ReturnSpec::OWNER)],
    ),
    ..CardRules::EMPTY
};
