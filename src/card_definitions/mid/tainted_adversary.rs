pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::DEATHTOUCH,
    triggers: &[
        TriggeredAbility::enters(&[Instruction::PayRepeatedManaReflexive {
            ability: 1,
            unit: ManaCost::with_symbols(2, &[ChoiceColor::Black]),
        }]),
        TriggeredAbility::untargeted(
            TriggerCondition::Reflexive,
            &[
                Instruction::PutCounters {
                    subject: Subject::Source,
                    kind: CounterKind::PlusOne,
                    amount: AmountValue::ChosenX,
                },
                Instruction::CreateTokens {
                    players: PlayerSet::Controller,
                    token: Card(8111),
                    amount: AmountValue::Sum(&[AmountValue::ChosenX, AmountValue::ChosenX]),
                    tapped: false,
                },
            ],
        ),
    ],
    ..CardRules::EMPTY
};
