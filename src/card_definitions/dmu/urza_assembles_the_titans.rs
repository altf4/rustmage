pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 1 },
            &[
                Instruction::scry(4),
                Instruction::may_if(OptionalCondition::LibraryNotEmpty, 1),
                Instruction::RevealTopMoveIf(LibrarySelectionFilter::Kinds(PLANESWALKER_KIND)),
            ],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 2 },
            &[Instruction::PutHandFilteredUpTo {
                filter: SearchFilter::Kinds(PLANESWALKER_KIND),
                maximum: AmountValue::Fixed(6),
            }],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 3 },
            &[Instruction::AllowControlledPlaneswalkerLoyaltyTwiceThisTurn],
        ),
    ],
    extras: &CardExtras {
        read_ahead: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
