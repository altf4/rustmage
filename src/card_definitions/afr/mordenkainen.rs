pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::loyalty(
            2,
            TargetPlan::NONE,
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
        ),
        ActivatedAbility::loyalty(
            -2,
            TargetPlan::NONE,
            &[Instruction::create_tokens(Card::from_catalogue_id(8681), 1)],
        ),
        ActivatedAbility::loyalty(
            -10,
            TargetPlan::NONE,
            &[
                Instruction::ExchangeHandAndLibrary,
                Instruction::ShuffleYourLibrary,
                Instruction::CreateEmblem(Card::from_catalogue_id(8691)),
            ],
        ),
    ],
    extras: &CardExtras {
        starting_loyalty: 5,
        ..CardExtras::EMPTY
    },

    ..CardRules::EMPTY
};
