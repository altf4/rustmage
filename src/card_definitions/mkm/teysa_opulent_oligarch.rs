pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::DEATHTOUCH,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::YOUR_END_STEP,
            &[
                Instruction::IfAmountAtLeast {
                    value: AmountValue::Stat(StatValue::OpponentLostLifeThisTurn),
                    minimum: 1,
                    skip: 1,
                },
                Instruction::create_tokens(Card::from_catalogue_id(5296), 1),
            ],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::OncePerTurn(&TriggerCondition::BattlefieldDeparture(DepartureRule {
                subtypes: &["Clue"],
                relation: CastRelation::You,
                ..DepartureRule::DIES
            })),
            &[Instruction::create_tokens(Card::from_catalogue_id(5477), 1)],
        ),
    ],
    ..CardRules::EMPTY
};
