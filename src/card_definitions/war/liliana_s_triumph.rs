// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::sacrifice(PlayerSet::Opponent, SacrificeFilter::CREATURE, 1),
            Instruction::If {
                guard: StepGuard::Expression {
                    value: StatValue::Count(CountFilter {
                        subtype: Some("Liliana"),
                        ..CountFilter::controlled(PLANESWALKER_KIND)
                    }),
                    minimum: Some(1),
                    maximum: None,
                },
                skip: 1,
            },
            Instruction::Discard(PlayerSet::Opponent, AmountValue::Fixed(1)),
        ],
    ),
    ..CardRules::EMPTY
};
