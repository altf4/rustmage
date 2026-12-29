pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::enters(&[Instruction::create_tokens(Card::from_catalogue_id(5246), 1)]),
        TriggeredAbility::untargeted(
            TriggerCondition::Sacrificed {
                filter: SacrificeFilter::FOOD,
                own_turn: false,
            },
            &[
                Instruction::MayPayMana {
                    cost: generic(1),
                    skip: 1,
                },
                Instruction::SelectLibrary(LibrarySelectionEffect::to_hand(
                    LibraryLook::Fixed(2),
                    LibrarySelectionSpec {
                        count: LibrarySelectionCount::Fixed(1),
                        filter: LibrarySelectionFilter::Permanent,
                        optional: true,
                        reveal: true,
                        remainder: LibraryRemainder::BottomAny,
                    },
                )),
            ],
        ),
    ],
    ..CardRules::EMPTY
};
