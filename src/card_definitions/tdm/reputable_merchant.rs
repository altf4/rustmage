pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEntersOrDies,
        targets: one(TargetRule::YOUR_CREATURE),
        program: &[Instruction::put_counters(
            Subject::Targets,
            CounterKind::PlusOne,
            1,
        )],
    }],
    extras: &CardExtras {
        cost_alternatives: &[
            ManaCost::with_symbols(4, &[ChoiceColor::Green]),
            ManaCost::with_symbols(4, &[ChoiceColor::Black]),
            ManaCost::with_symbols(2, &[ChoiceColor::Black, ChoiceColor::Green]),
            ManaCost::with_symbols(4, &[ChoiceColor::White]),
            ManaCost::with_symbols(2, &[ChoiceColor::White, ChoiceColor::Green]),
            ManaCost::with_symbols(2, &[ChoiceColor::White, ChoiceColor::Black]),
            ManaCost::with_symbols(
                0,
                &[ChoiceColor::White, ChoiceColor::Black, ChoiceColor::Green],
            ),
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
