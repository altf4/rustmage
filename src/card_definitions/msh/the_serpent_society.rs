pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Ward,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::MayPayWardPoison { amount: 5, skip: 2 },
                Instruction::PayWardPoison(5),
                Instruction::Skip(1),
                Instruction::CounterRelated,
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::BattlefieldDeparture(DepartureRule {
                keywords: Keywords::DEATHTOUCH,
                ..DepartureRule::YOUR_OTHER_CREATURE_DIES
            }),
            targets: TargetPlan::NONE,
            program: &[Instruction::sacrifice(
                PlayerSet::Opponent,
                SacrificeFilter {
                    tokens: Some(false),
                    ..SacrificeFilter::CREATURE
                },
                1,
            )],
        },
    ],
    activated: &[],
    enters: Counters {
        plus_one: 0,
        minus_one: 0,
        stun: 0,
        loyalty: 0,
        lore: 0,
    },
    entry: EntryTapped::Never,
    keywords: Keywords::DEATHTOUCH,
    ..CardRules::EMPTY
};
