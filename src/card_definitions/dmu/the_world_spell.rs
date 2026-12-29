const LOOK: &[Instruction] = &[Instruction::SelectLibrary(LibrarySelectionEffect::to_hand(
    LibraryLook::Fixed(7),
    LibrarySelectionSpec {
        count: LibrarySelectionCount::Fixed(1),
        filter: LibrarySelectionFilter::AllOf(&[
            LibrarySelectionFilter::Kinds(PERMANENT_KINDS),
            LibrarySelectionFilter::NonSubtype("Saga"),
        ]),
        optional: true,
        reveal: true,
        remainder: LibraryRemainder::BottomRandom,
    },
))];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::untargeted(TriggerCondition::Chapter { number: 1 }, LOOK),
        TriggeredAbility::untargeted(TriggerCondition::Chapter { number: 2 }, LOOK),
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 3 },
            &[Instruction::DeployFilteredHandPermanents {
                maximum: 2,
                filter: SearchFilter::NonSubtype("Saga"),
            }],
        ),
    ],
    extras: &CardExtras {
        read_ahead: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
