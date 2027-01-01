pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 5,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility::loyalty(
            1,
            one(TargetRule::PLAYER),
            &[Instruction::discard_from(
                PlayerSet::Targeted,
                AmountValue::Fixed(1),
            )],
        ),
        ActivatedAbility::loyalty(
            -2,
            TargetPlan::NONE,
            &[Instruction::search_required(SearchSpec {
                filter: SearchFilter::Any,
                maximum: 1,
                destination: SearchDestination::Top,
                tapped: false,
                reveal: false,
            })],
        ),
        ActivatedAbility::loyalty(
            -8,
            TargetPlan::NONE,
            &[Instruction::ReturnGraveyardCreatures {
                players: PlayerSet::Each,
                maximum_mana_value: u64::MAX,
            }],
        ),
    ],
    ..CardRules::EMPTY
};
