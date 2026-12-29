// Typed implementation from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(
            5,
            TargetRule::Grouped {
                base: &TargetRule::in_your_graveyard(CREATURE_KIND),
                constraint: TargetGroupConstraint::DistinctColorSlots,
            },
        ),
        &[Instruction::RETURN_TO_HAND],
    ),
    ..CardRules::EMPTY
};
