pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: one(TargetRule::OPPOSING_CREATURE),
            program: &[Instruction::damage_amount(AmountValue::Stat(
                StatValue::Count(CountFilter::controlled(CREATURE_KIND)),
            ))],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfDies,
            targets: TargetPlan::up_to(2, TargetRule::CREATURE),
            program: &[Instruction::put_counters(
                Subject::Targets,
                CounterKind::PlusOne,
                1,
            )],
        },
    ],
    extras: &CardExtras {
        cost_alternatives: &[
            ManaCost::with_symbols(2, &[ChoiceColor::White, ChoiceColor::Red, ChoiceColor::Red]),
            ManaCost::with_symbols(
                2,
                &[ChoiceColor::White, ChoiceColor::White, ChoiceColor::Red],
            ),
            ManaCost::with_symbols(2, &[ChoiceColor::White; 3]),
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
