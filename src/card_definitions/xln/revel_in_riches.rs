pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::BattlefieldDeparture(DepartureRule {
                relation: CastRelation::Opponent,
                ..DepartureRule::CREATURE_DIES
            }),
            &[Instruction::create_tokens(Card::from_catalogue_id(5302), 1)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::InterveningIf {
                guard: StepGuard::at_least(
                    StatValue::Count(CountFilter {
                        subtype: Some("Treasure"),
                        ..CountFilter::controlled(0)
                    }),
                    10,
                ),
                event: &TriggerCondition::YOUR_UPKEEP,
            },
            &[Instruction::WinGame],
        ),
    ],
    ..CardRules::EMPTY
};
