pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 3),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfCycled,
            targets: one(TargetRule::CREATURE),
            program: &[
                Instruction::may(1),
                Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 1),
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfDies,
            targets: one(TargetRule::CREATURE),
            program: &[
                Instruction::may(1),
                Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 1),
            ],
        },
    ],
    activated: &[ActivatedAbility::cycling(ManaCost::with_symbols(
        2,
        &[ChoiceColor::Green],
    ))],
    ..CardRules::EMPTY
};
