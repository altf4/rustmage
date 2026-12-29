pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(
            3,
            TargetRule::Grouped {
                base: &TargetRule::in_your_graveyard(1),
                constraint: TargetGroupConstraint::TotalManaValueAtMost(3),
            },
        ),
        &[Instruction::ReturnTargets(ReturnSpec::OWNER)],
    ),
    ..CardRules::EMPTY
};
