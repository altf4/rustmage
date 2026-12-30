pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::enters(&[
        Instruction::CreateTokensThenCounters {
            token: Card::from_catalogue_id(5347),
            amount: 1,
            kind: CounterKind::PlusOne,
            counters: AmountValue::Stat(StatValue::ControllerHandSize),
        },
    ])],
    extras: &CardExtras {
        cost_alternatives: &[
            ManaCost::with_symbols(
                0,
                &[
                    ChoiceColor::Blue,
                    ChoiceColor::Blue,
                    ChoiceColor::Blue,
                    ChoiceColor::Green,
                ],
            ),
            ManaCost::with_symbols(
                0,
                &[
                    ChoiceColor::Blue,
                    ChoiceColor::Blue,
                    ChoiceColor::Green,
                    ChoiceColor::Green,
                ],
            ),
            ManaCost::with_symbols(
                0,
                &[
                    ChoiceColor::Blue,
                    ChoiceColor::Green,
                    ChoiceColor::Green,
                    ChoiceColor::Green,
                ],
            ),
            ManaCost::with_symbols(0, &[ChoiceColor::Green; 4]),
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
