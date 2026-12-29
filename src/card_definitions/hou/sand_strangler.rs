const DESERTS: StepGuard = StepGuard::Expression {
    value: StatValue::CountUnion(&[
        CountFilter {
            zone: CountZone::Battlefield,
            relation: 0,
            kind: 0,
            exclude: 0,
            subtype: Some("Desert"),
            basic: false,
            other: false,
            cards_only: false,
        },
        CountFilter {
            zone: CountZone::Graveyard,
            relation: 0,
            kind: 0,
            exclude: 0,
            subtype: Some("Desert"),
            basic: false,
            other: false,
            cards_only: true,
        },
    ]),
    minimum: Some(1),
    maximum: None,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            guard: DESERTS,
            event: &TriggerCondition::SelfEnters,
        },
        targets: one(TargetRule::CREATURE),
        program: &[Instruction::May { skip: 1 }, Instruction::damage(3)],
    }],
    ..CardRules::EMPTY
};
