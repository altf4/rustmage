pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 4,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility::loyalty(
            1,
            TargetPlan::NONE,
            &[
                Instruction::CreatureStatsUntilNextTurn {
                    filter: CreatureFilter::YOURS,
                    power: 1,
                    toughness: 0,
                },
                Instruction::affect_group(
                    BattlefieldGroup::YOUR_CREATURES,
                    BattlefieldGroupEffect::GrantUntilNextTurn(Keywords::LIFELINK),
                ),
            ],
        ),
        ActivatedAbility::loyalty(
            -2,
            TargetPlan::NONE,
            &[Instruction::create_tokens(
                Card::from_catalogue_id(19313),
                1,
            )],
        ),
        ActivatedAbility::loyalty(
            -6,
            TargetPlan::NONE,
            &[Instruction::CreateEmblem(Card::from_catalogue_id(19318))],
        ),
    ],
    ..CardRules::EMPTY
};
