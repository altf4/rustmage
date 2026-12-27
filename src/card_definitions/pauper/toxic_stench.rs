pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::Creature,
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
            Instruction::DestroyWithoutRegeneration,
            Instruction::Skip(1),
            Instruction::Grow {
                subject: Subject::Targets,
                power: -1,
                toughness: -1,
            },
        ],
    ),
    ..CardRules::EMPTY
};
