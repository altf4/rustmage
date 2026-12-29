// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::sacrifice(PlayerSet::Opponent, SacrificeFilter::CREATURE, 1),
            Instruction::If {
                guard: StepGuard::at_least(
                    StatValue::Count(CountFilter {
                        subtype: Some("Liliana"),
                        ..CountFilter::controlled(PLANESWALKER_KIND)
                    }),
                    1,
                ),
                skip: 1,
            },
            Instruction::discard_from(PlayerSet::Opponent, AmountValue::Fixed(1)),
        ],
    ),
    ..CardRules::EMPTY
};
