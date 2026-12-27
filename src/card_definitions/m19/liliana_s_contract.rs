// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::Draw(PlayerSet::Controller, 4),
                Instruction::LoseLife(PlayerSet::Controller, 4),
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::AtStep {
                step: TriggerStep::Upkeep,
                relation: CastRelation::You,
                guard: StepGuard::Expression {
                    value: StatValue::DistinctNames(CountFilter {
                        zone: CountZone::Battlefield,
                        relation: 0,
                        kind: 0,
                        exclude: 0,
                        subtype: Some("Demon"),
                        basic: false,
                        other: false,
                        cards_only: false,
                    }),
                    minimum: Some(4),
                    maximum: None,
                },
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::WinGame],
        },
    ],
    ..CardRules::EMPTY
};
