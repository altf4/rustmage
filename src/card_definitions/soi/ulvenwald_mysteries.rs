pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::on_departure(
            DepartureRule {
                nontoken: true,
                ..DepartureRule::YOUR_CREATURE_DIES
            },
            &[Instruction::investigate(Card::from_catalogue_id(5296), 1)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Sacrificed {
                own_turn: false,
                filter: SacrificeFilter {
                    subtype: Some("Clue"),
                    ..SacrificeFilter::ANY
                },
            },
            &[Instruction::create_tokens(Card::from_catalogue_id(5241), 1)],
        ),
    ],
    ..CardRules::EMPTY
};
