pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Any),
        &[
            Instruction::damage(5),
            Instruction::If {
                guard: StepGuard::Expression {
                    value: StatValue::Count(CountFilter {
                        subtype: Some("Dragon"),
                        ..CountFilter::controlled(0)
                    }),
                    minimum: None,
                    maximum: Some(0),
                },
                skip: 1,
            },
            Instruction::damage_players(PlayerSet::Controller, 2),
        ],
    ),
    ..CardRules::EMPTY
};
