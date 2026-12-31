pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    extras: &CardExtras {
        has_delve: true,
        ..CardExtras::EMPTY
    },
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            alternatives: &[
                ManaCost::with_symbols(2, &[ChoiceColor::Green, ChoiceColor::Blue]),
                ManaCost::with_symbols(2, &[ChoiceColor::Blue; 2]),
            ],
            ..ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Green; 2]))
        },
        &[
            Instruction::mill(PlayerSet::Controller, 2),
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::ReturnControllerGraveyardToHandRememberManaValue(
                    SearchFilter::Nonland,
                ),
                players: PlayerSet::Opponent,
                filter: SacrificeFilter::ANY,
                amount: AmountValue::Fixed(1),
                optional_skip: None,
            },
        ],
    )],
    ..CardRules::EMPTY
};
