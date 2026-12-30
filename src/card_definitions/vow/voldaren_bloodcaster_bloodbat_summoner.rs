pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    keywords: Keywords::FLYING,
    triggers: &[
        TriggeredAbility::on_departure(
            DepartureRule::SELF_OR_YOUR_CREATURE_DIES.nontoken(),
            &[Instruction::create_tokens(Card::from_catalogue_id(5346), 1)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::InterveningIf {
                event: &TriggerCondition::YouCreateTokenWithSubtype("Blood"),
                guard: StepGuard::at_least(
                    StatValue::Tokens(CountFilter {
                        subtype: Some("Blood"),
                        ..CountFilter::controlled(0)
                    }),
                    5,
                ),
            },
            &[Instruction::TransformSource],
        ),
    ],
    extras: &CardExtras::TRANSFORMING,
    ..CardRules::EMPTY
};
