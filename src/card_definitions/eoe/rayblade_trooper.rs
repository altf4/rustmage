pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    extras: &CardExtras {
        warp: Some(&WarpSpec::fixed(ManaCost {
            colored: [1, 0, 0, 0, 0, 0],
            generic: 1,
        })),
        ..CardExtras::EMPTY
    },
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: one(TargetRule::YOUR_CREATURE),
            program: &[Instruction::put_counters(
                Subject::Targets,
                CounterKind::PlusOne,
                1,
            )],
        },
        TriggeredAbility {
            condition: TriggerCondition::BattlefieldDeparture(DepartureRule {
                nontoken: true,
                counters: DepartureCounters::Kind(CounterKind::PlusOne),
                ..DepartureRule::YOUR_CREATURE_DIES
            }),
            targets: TargetPlan::NONE,
            program: &[Instruction::create_tokens(Card(5241), 1)],
        },
    ],
    ..CardRules::EMPTY
};
