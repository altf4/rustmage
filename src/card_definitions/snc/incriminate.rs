// Typed implementation from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::exactly(
            2,
            TargetRule::Grouped {
                base: &TargetRule::CREATURE,
                constraint: TargetGroupConstraint::SameController,
            },
        ),
        &[Instruction::ChooseObjects {
            kind: EffectChoiceKind::SacrificeAmongTargetGroup(0),
            players: PlayerSet::TargetController,
            filter: SacrificeFilter::ANY,
            amount: AmountValue::Fixed(1),
            optional_skip: None,
        }],
    ),
    ..CardRules::EMPTY
};
