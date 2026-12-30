const MOUNTAINS: CountFilter = CountFilter {
    subtype: Some("Mountain"),
    ..CountFilter::controlled(LAND_KIND)
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::loyalty(
            2,
            TargetPlan::NONE,
            &[Instruction::search(SearchSpec::reveal_to_hand(
                SearchFilter::AllOf(&[SearchFilter::BasicLand, SearchFilter::Subtype("Mountain")]),
                1,
            ))],
        ),
        ActivatedAbility::loyalty(
            -3,
            one(TargetRule::CREATURE),
            &[Instruction::damage_amount(AmountValue::Stat(
                StatValue::Count(MOUNTAINS),
            ))],
        ),
        ActivatedAbility::loyalty(
            -7,
            TargetPlan::NONE,
            &[Instruction::CreateEmblem(Card::from_catalogue_id(6685))],
        ),
    ],
    extras: &CardExtras {
        starting_loyalty: 4,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
