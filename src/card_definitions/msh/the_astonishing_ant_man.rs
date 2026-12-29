// Direct complete typed Oracle implementation using the shared counter core.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::CardDrawn {
            relation: CastRelation::You,
            ordinal: None,
        },
        &[Instruction::put_counters(
            Subject::Source,
            CounterKind::PlusOne,
            1,
        )],
    )],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            tap: true,
            ..ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Green]))
        },
        &[
            Instruction::SourceCounterCost {
                kind: CounterKind::PlusOne,
            },
            Instruction::CreateTokens {
                players: PlayerSet::Controller,
                token: Card(5249),
                amount: AmountValue::PaidSourceCounterQuantity(CounterKind::PlusOne),
                tapped: false,
            },
        ],
    )],
    ..CardRules::EMPTY
};
