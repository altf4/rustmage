const CONTROLLED: CountFilter = CountFilter {
    zone: CountZone::Battlefield,
    relation: 0,
    kind: 0,
    exclude: 0,
    subtype: None,
    basic: false,
    other: false,
    cards_only: false,
};
const GOALS: StatValue = StatValue::Sum(&[
    StatValue::AtLeast {
        value: &StatValue::Colors(CONTROLLED),
        minimum: 5,
    },
    StatValue::AtLeast {
        value: &StatValue::CardTypesUnion(&[
            CONTROLLED,
            CountFilter {
                zone: CountZone::Graveyard,
                cards_only: true,
                ..CONTROLLED
            },
        ]),
        minimum: 6,
    },
    StatValue::ControllerLifeAboveStarting { minimum: 0 },
]);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::GainLife(PlayerSet::Each, AmountValue::Fixed(5)),
                Instruction::Draw(PlayerSet::Each, AmountValue::Fixed(1)),
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::InterveningIf {
                event: &TriggerCondition::AtStep {
                    step: TriggerStep::Upkeep,
                    relation: CastRelation::You,
                    guard: StepGuard::Always,
                },
                guard: StepGuard::Expression {
                    value: GOALS,
                    minimum: Some(3),
                    maximum: None,
                },
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::WinGame],
        },
    ],
    ..CardRules::EMPTY
};
