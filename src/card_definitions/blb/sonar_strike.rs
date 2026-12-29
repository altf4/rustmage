const TAPPED_CREATURE: TargetRule = TargetRule::Object(ObjectTarget {
    kinds: 1,
    tapped: true,
    ..ObjectTarget::ANY
});
const CONTROLS_BAT: StatValue = StatValue::Count(CountFilter {
    zone: CountZone::Battlefield,
    relation: 0,
    kind: 0,
    exclude: 0,
    subtype: Some("Bat"),
    basic: false,
    other: false,
    cards_only: false,
});

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Union(&[
            TargetRule::Filtered {
                base: &TargetRule::CREATURE,
                predicate: &TargetPredicate::AttackingOrBlocking,
            },
            TAPPED_CREATURE,
        ])),
        &[
            Instruction::damage(4),
            Instruction::If {
                guard: StepGuard::Expression {
                    value: CONTROLS_BAT,
                    minimum: Some(1),
                    maximum: None,
                },
                skip: 1,
            },
            Instruction::gain_life(3),
        ],
    ),
    ..CardRules::EMPTY
};
