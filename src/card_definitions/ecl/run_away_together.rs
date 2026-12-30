// Direct typed behavior from the paired complete Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::exactly(
            2,
            TargetRule::Grouped {
                base: &TargetRule::CREATURE,
                constraint: TargetGroupConstraint::DifferentControllers,
            },
        ),
        &[Instruction::RETURN_TO_HAND],
    ),
    ..CardRules::EMPTY
};
