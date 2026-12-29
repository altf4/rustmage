pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::CREATURE,
            predicate: &TargetPredicate::WithoutColors(4),
        }),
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
            Instruction::DESTROY_WITHOUT_REGENERATION,
            Instruction::Skip(1),
            Instruction::grow(Subject::Targets, -1, -1),
        ],
    ),
    ..CardRules::EMPTY
};
