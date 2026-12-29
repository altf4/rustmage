pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::BattlefieldDeparture(DepartureRule {
                kinds: CREATURE_KIND | PLANESWALKER_KIND,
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
                guard: StepGuard::at_least(
                    StatValue::Count(CountFilter {
                        subtype: Some("Plains"),
                        ..CountFilter::controlled(LAND_KIND)
                    }),
                    1,
                ),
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
