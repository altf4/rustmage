const LOYALTY: ActivatedAbility = ActivatedAbility {
    sorcery: true,
    ..ActivatedAbility::untargeted(ActivationCost::ZERO, &[])
};
const MOUNTAINS: CountFilter = CountFilter {
    subtype: Some("Mountain"),
    ..CountFilter::controlled(LAND_KIND)
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility {
            cost: ActivationCost::loyalty(2),
            program: &[Instruction::search(SearchSpec::reveal_to_hand(
                SearchFilter::AllOf(&[SearchFilter::BasicLand, SearchFilter::Subtype("Mountain")]),
                1,
            ))],
            ..LOYALTY
        },
        ActivatedAbility {
            cost: ActivationCost::loyalty(-3),
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::damage_amount(AmountValue::Stat(
                StatValue::Count(MOUNTAINS),
            ))],
            ..LOYALTY
        },
        ActivatedAbility {
            cost: ActivationCost::loyalty(-7),
            program: &[Instruction::CreateEmblem(Card::from_catalogue_id(6685))],
            ..LOYALTY
        },
    ],
    extras: &CardExtras {
        starting_loyalty: 4,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
