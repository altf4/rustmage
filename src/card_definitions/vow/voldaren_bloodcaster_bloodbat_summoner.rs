pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    keywords: Keywords::FLYING,
    triggers: &[
        TriggeredAbility::dies(&[Instruction::create_tokens(Card::from_catalogue_id(5346), 1)]),
        TriggeredAbility::untargeted(
            TriggerCondition::BattlefieldDeparture(DepartureRule {
                nontoken: true,
                ..DepartureRule::YOUR_OTHER_CREATURE_DIES
            }),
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
    extras: &CardExtras {
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
