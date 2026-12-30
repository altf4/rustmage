pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 5,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility::loyalty(
            0,
            TargetPlan::NONE,
            &[Instruction::create_tokens(
                Card::from_catalogue_id(10648),
                2,
            )],
        ),
        ActivatedAbility::loyalty(
            -3,
            one(TargetRule::CREATURE),
            &[Instruction::DESTROY, Instruction::draw(1)],
        ),
        ActivatedAbility::loyalty(
            -6,
            TargetPlan::NONE,
            &[Instruction::CreateEmblem(Card::from_catalogue_id(10649))],
        ),
    ],
    ..CardRules::EMPTY
};
