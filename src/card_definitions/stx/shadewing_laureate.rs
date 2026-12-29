pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::BattlefieldDeparture(DepartureRule {
            keywords: Keywords::FLYING,
            ..DepartureRule::YOUR_OTHER_CREATURE_DIES
        }),
        targets: one(TargetRule::YOUR_CREATURE),
        program: &[Instruction::put_counters(
            Subject::Targets,
            CounterKind::PlusOne,
            1,
        )],
    }],
    extras: &CardExtras {
        cost_alternatives: &[ManaCost::with_symbols(
            0,
            &[ChoiceColor::White, ChoiceColor::White, ChoiceColor::Black],
        )],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
