pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(
            usize::MAX,
            TargetRule::Grouped {
                base: &TargetRule::graveyard(0, TargetRelation::Any),
                constraint: TargetGroupConstraint::SameGraveyard,
            },
        ),
        &[Instruction::TargetsExactlyX, Instruction::EXILE],
    ),
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
