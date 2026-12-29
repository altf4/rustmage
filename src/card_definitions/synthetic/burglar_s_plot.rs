// Exact two-target all-or-nothing exchange; legality uses current card types.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            min: 2,
            max: 2,
            rule: TargetRule::Grouped {
                base: &TargetRule::NONLAND_PERMANENT,
                constraint: TargetGroupConstraint::SharedCardType,
            },
        }),
        &[Instruction::ExchangeControlTargets],
    ),
    ..CardRules::EMPTY
};
