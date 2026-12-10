pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 1 },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::Scry(4),
                Instruction::MayIfLibraryNotEmpty { skip: 1 },
                Instruction::RevealTopMoveIf(LibrarySelectionFilter::Kinds(64)),
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 2 },
            targets: TargetPlan::NONE,
            program: &[Instruction::PutHandFilteredUpTo {
                filter: SearchFilter::Kinds(64),
                maximum: AmountValue::Fixed(6),
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 3 },
            targets: TargetPlan::NONE,
            program: &[Instruction::AllowControlledPlaneswalkerLoyaltyTwiceThisTurn],
        },
    ],
    extras: &CardExtras {
        read_ahead: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
