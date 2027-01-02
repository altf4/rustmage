const SWAMPS: AmountValue = AmountValue::Stat(StatValue::Count(CountFilter {
    subtype: Some("Swamp"),
    ..CountFilter::controlled(LAND_KIND)
}));

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 3,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility::loyalty(
            1,
            TargetPlan::NONE,
            &[Instruction::search(SearchSpec::reveal_to_hand(
                SearchFilter::Subtype("Swamp"),
                1,
            ))],
        ),
        ActivatedAbility::loyalty(
            -3,
            one(TargetRule::CREATURE),
            &[
                Instruction::IfAmountAtLeast {
                    value: SWAMPS,
                    minimum: 1,
                    skip: 4,
                },
                Instruction::may(2),
                Instruction::Grow {
                    subject: Subject::Targets,
                    amount: SWAMPS,
                    power: 1,
                    toughness: 1,
                },
                Instruction::Skip(1),
                Instruction::Grow {
                    subject: Subject::Targets,
                    amount: SWAMPS,
                    power: -1,
                    toughness: -1,
                },
            ],
        ),
        ActivatedAbility::loyalty(
            -6,
            TargetPlan::NONE,
            &[Instruction::CreateEmblem(Card::from_catalogue_id(19958))],
        ),
    ],
    ..CardRules::EMPTY
};
