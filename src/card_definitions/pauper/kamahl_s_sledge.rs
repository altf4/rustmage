pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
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
            Instruction::DamageWithController {
                damage: 4,
                controller_damage: 4,
            },
            Instruction::Skip(1),
            Instruction::Damage(4),
        ],
    ),
    ..CardRules::EMPTY
};
