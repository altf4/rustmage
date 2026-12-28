pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::If {
                guard: StepGuard::Expression {
                    value: StatValue::Count(CountFilter {
                        zone: CountZone::Graveyard,
                        relation: 0,
                        kind: 0,
                        exclude: 0,
                        subtype: None,
                        basic: false,
                        other: false,
                        cards_only: true,
                    }),
                    minimum: Some(7),
                    maximum: None,
                },
                skip: 2,
            },
            Instruction::AddMana(ManaProduction::Fixed([0, 0, 5, 0, 0, 0])),
            Instruction::Skip(1),
            Instruction::AddMana(ManaProduction::Fixed([0, 0, 3, 0, 0, 0])),
        ],
    ),
    ..CardRules::EMPTY
};
