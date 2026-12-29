pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::BattlefieldDeparture(DepartureRule {
                kinds: CREATURE_KIND | PLANESWALKER_KIND,
                relation: CastRelation::You,
                ..DepartureRule::DIES
            }),
            &[
                Instruction::may_sacrifice(SacrificeFilter::SOURCE, 1),
                Instruction::create_tokens(Card::from_catalogue_id(11892), 1),
            ],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::InterveningIf {
                guard: StepGuard::at_least(
                    StatValue::Count(CountFilter {
                        subtype: Some("Plains"),
                        ..CountFilter::controlled(LAND_KIND)
                    }),
                    1,
                ),
                event: &TriggerCondition::SelfDiscardedByOpponentEffect,
            },
            &[Instruction::create_tokens(
                Card::from_catalogue_id(11892),
                1,
            )],
        ),
    ],
    ..CardRules::EMPTY
};
