const HALF_ROUNDED_UP: AmountValue = AmountValue::Divided {
    value: &AmountValue::Sum(&[AmountValue::RememberedExileManaValue, AmountValue::Fixed(1)]),
    divisor: printed_nonzero!(2),
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[
        TriggeredAbility::ward::<2>(),
        TriggeredAbility::enters(&[
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::MoveOwnedGraveyardCard {
                    kinds: INSTANT_OR_SORCERY,
                    to_bottom: false,
                },
                players: PlayerSet::Controller,
                amount: AmountValue::Fixed(1),
                optional_skip: None,
                filter: SacrificeFilter::ANY,
            },
            Instruction::PutCounters {
                subject: Subject::Source,
                kind: CounterKind::PlusOne,
                amount: HALF_ROUNDED_UP,
            },
        ]),
    ],
    ..CardRules::EMPTY
};
