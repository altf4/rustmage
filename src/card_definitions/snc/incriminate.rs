// Typed implementation from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            rule: TargetRule::Grouped {
                base: &TargetRule::CREATURE,
                constraint: TargetGroupConstraint::SameController,
            },
            min: 2,
            max: 2,
        }),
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
