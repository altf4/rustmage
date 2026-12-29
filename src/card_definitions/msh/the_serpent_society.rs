pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::Ward,
            &[
                Instruction::MayPayWardPoison { amount: 5, skip: 2 },
                Instruction::PayWardPoison(5),
                Instruction::Skip(1),
                Instruction::CounterRelated,
            ],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::BattlefieldDeparture(DepartureRule {
                keywords: Keywords::DEATHTOUCH,
                ..DepartureRule::YOUR_OTHER_CREATURE_DIES
            }),
            &[Instruction::sacrifice(
                PlayerSet::Opponent,
                SacrificeFilter {
                    tokens: Some(false),
                    ..SacrificeFilter::CREATURE
                },
                1,
            )],
        ),
    ],
    keywords: Keywords::DEATHTOUCH,
    ..CardRules::EMPTY
};
