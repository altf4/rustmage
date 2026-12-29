pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::loyalty(2),
                &[
                    Instruction::draw(2),
                    Instruction::ChooseObjects {
                        kind: EffectChoiceKind::BottomHand,
                        filter: SacrificeFilter::ANY,
                        players: PlayerSet::Controller,
                        amount: AmountValue::Fixed(1),
                        optional_skip: None,
                    },
                ],
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::loyalty(-2),
                &[Instruction::create_tokens(Card::from_catalogue_id(8681), 1)],
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::loyalty(-10),
                &[
                    Instruction::ExchangeHandAndLibrary,
                    Instruction::ShuffleYourLibrary,
                    Instruction::CreateEmblem(Card::from_catalogue_id(8691)),
                ],
            )
        },
    ],
    extras: &CardExtras {
        starting_loyalty: 5,
        ..CardExtras::EMPTY
    },

    ..CardRules::EMPTY
};
