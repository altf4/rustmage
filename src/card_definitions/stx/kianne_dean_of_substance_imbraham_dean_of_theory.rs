const STUDIED: StatValue = StatValue::DistinctManaValuesWithCounter {
    filter: CountFilter {
        exclude: LAND_KIND,
        ..CountFilter::exile(CastRelation::You, 0)
    },
    counter: CounterKind::Study,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[
        ActivatedAbility::tap(&[
            Instruction::ExileTopLibrary {
                players: PlayerSet::Controller,
                amount: AmountValue::Fixed(1),
                result: LibraryExile::Remember,
            },
            Instruction::IfExiledLibraryCard {
                land: true,
                skip: 2,
            },
            Instruction::ReturnExiledResultToHands,
            Instruction::Skip(1),
            Instruction::PutCountersOnRememberedExiles {
                kind: CounterKind::Study,
                amount: 1,
            },
        ]),
        ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(4, &[ChoiceColor::Green])),
            &[Instruction::CreateTokensThenCounters {
                token: Card::from_catalogue_id(5347),
                amount: 1,
                kind: CounterKind::PlusOne,
                counters: AmountValue::Stat(STUDIED),
            }],
        ),
    ],
    ..CardRules::EMPTY
};
