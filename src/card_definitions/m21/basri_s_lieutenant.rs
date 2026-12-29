pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    keywords: Keywords::VIGILANCE.union(Keywords::PROTECTION_MULTICOLORED),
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
        TriggeredAbility::untargeted(
            TriggerCondition::BattlefieldDeparture(DepartureRule {
                counters: DepartureCounters::Kind(CounterKind::PlusOne),
                ..DepartureRule::YOUR_CREATURE_DIES
            }),
            &[Instruction::create_tokens(Card(5259), 1)],
        ),
    ],
    ..CardRules::EMPTY
};
