pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::loyalty(
            1,
            TargetPlan::NONE,
            &[Instruction::affect_group(
                BattlefieldGroup::YOUR_CREATURES,
                BattlefieldGroupEffect::Modify {
                    power: 1,
                    toughness: 0,
                    amount: AmountValue::Fixed(1),
                    keywords: Keywords::HASTE,
                },
            )],
        ),
        ActivatedAbility::loyalty(
            0,
            TargetPlan::NONE,
            &[Instruction::create_tokens(Card::from_catalogue_id(7236), 1)],
        ),
        ActivatedAbility::loyalty(
            -6,
            TargetPlan::NONE,
            &[Instruction::CreateEmblem(Card::from_catalogue_id(8692))],
        ),
    ],
    extras: &CardExtras {
        starting_loyalty: 4,
        ..CardExtras::EMPTY
    },

    ..CardRules::EMPTY
};
