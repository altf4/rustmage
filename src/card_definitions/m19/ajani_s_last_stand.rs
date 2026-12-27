pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::PermanentToGraveyard {
                kinds: 65,
                relation: CastRelation::You,
                exclude_source_kinds: 0,
            },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::IfSubjectControlledBy {
                    subject: Subject::Source,
                    controller: PlayerSet::Controller,
                    skip: 3,
                },
                Instruction::MayIfSourceOnBattlefield { skip: 2 },
                Instruction::SacrificeSourceOrSkip { skip: 1 },
                Instruction::CreateTokens {
                    token: Card::from_catalogue_id(11892),
                    amount: 1,
                    tapped: false,
                },
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::InterveningIf {
                guard: StepGuard::Expression {
                    value: StatValue::Count(CountFilter {
                        zone: CountZone::Battlefield,
                        relation: 0,
                        kind: 2,
                        exclude: 0,
                        subtype: Some("Plains"),
                        basic: false,
                        other: false,
                        cards_only: false,
                    }),
                    minimum: Some(1),
                    maximum: None,
                },
                event: &TriggerCondition::SelfDiscardedByOpponentEffect,
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::CreateTokens {
                token: Card::from_catalogue_id(11892),
                amount: 1,
                tapped: false,
            }],
        },
    ],
    ..CardRules::EMPTY
};
