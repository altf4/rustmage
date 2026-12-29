pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::SelfOffspring,
            &[Instruction::copy_tokens_with(
                Subject::Source,
                1,
                CopyExceptions {
                    base: Some((1, 1)),
                    ..CopyExceptions::NONE
                },
            )],
        ),
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::up_to(1, TargetRule::CREATURE),
            program: &[
                Instruction::Tap(Subject::Targets),
                Instruction::put_counters(Subject::Targets, CounterKind::Stun, 1),
            ],
        },
    ],
    extras: &CardExtras {
        offspring_cost: Some(ManaCost::with_symbols(1, &[ChoiceColor::Blue])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
