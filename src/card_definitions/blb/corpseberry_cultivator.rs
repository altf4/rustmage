pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::YOUR_BEGINNING_OF_COMBAT,
            &[Instruction::Forage { skip: 0 }],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Foraged,
            &[Instruction::put_counters(
                Subject::Source,
                CounterKind::PlusOne,
                1,
            )],
        ),
    ],
    extras: &CardExtras {
        cost_alternatives: &[
            ManaCost::with_symbols(1, &[ChoiceColor::Black, ChoiceColor::Green]),
            ManaCost::with_symbols(1, &[ChoiceColor::Black; 2]),
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
