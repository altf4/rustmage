pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::loyalty(
            1,
            TargetPlan::NONE,
            &[Instruction::create_tapped_tokens(
                Card::from_catalogue_id(6972),
                1,
            )],
        ),
        ActivatedAbility::loyalty(
            -1,
            TargetPlan::NONE,
            &[
                Instruction::MayPayGenericX {
                    maximum: None,
                    skip: 1,
                },
                Instruction::SelectLibrary(LibrarySelectionEffect::to_hand(
                    LibraryLook::Amount(AmountValue::ResolutionManaPaid),
                    LibrarySelectionSpec {
                        count: LibrarySelectionCount::Fixed(1),
                        filter: LibrarySelectionFilter::Any,
                        optional: false,
                        reveal: false,
                        remainder: LibraryRemainder::BottomRandom,
                    },
                )),
            ],
        ),
        ActivatedAbility::loyalty(
            -7,
            TargetPlan::NONE,
            &[Instruction::CreateEmblem(Card::from_catalogue_id(6983))],
        ),
    ],
    extras: &CardExtras {
        starting_loyalty: 4,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
