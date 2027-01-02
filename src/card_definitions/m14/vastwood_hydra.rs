pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    extras: &CardExtras {
        x_symbols: 1,
        x_entry_counters: true,
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility::dies(&[Instruction::ChooseObjects {
        kind: EffectChoiceKind::CounterDistribution {
            kind: CounterKind::PlusOne,
            filter: BattlefieldFilter::YOUR_CREATURE,
        },
        players: PlayerSet::Controller,
        filter: SacrificeFilter::ANY,
        amount: AmountValue::SourceCounterQuantity(CounterKind::PlusOne),
        optional_skip: Some(0),
    }])],
    ..CardRules::EMPTY
};
