// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::exactly(
            2,
            TargetRule::Grouped {
                base: &TargetRule::PERMANENT,
                constraint: TargetGroupConstraint::SharedPermanentType,
            },
        ),
        &[Instruction::ExchangeControlTargetGroup(0)],
    ),
    ..CardRules::EMPTY
};
