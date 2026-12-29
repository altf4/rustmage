pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::BattlefieldDeparture(DepartureRule {
                kinds: 1 | PLANESWALKER_KIND,
                relation: CastRelation::You,
                ..DepartureRule::DIES
            }),
            targets: TargetPlan::NONE,
            program: &[
                Instruction::may_sacrifice(SacrificeFilter::SOURCE, 1),
                Instruction::create_tokens(Card::from_catalogue_id(11892), 1),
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
            program: &[Instruction::create_tokens(
                Card::from_catalogue_id(11892),
                1,
            )],
        },
    ],
    ..CardRules::EMPTY
};
