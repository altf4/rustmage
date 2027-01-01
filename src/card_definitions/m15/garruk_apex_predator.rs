pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 5,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility::loyalty(
            1,
            one(TargetRule::Object(ObjectTarget {
                kinds: PLANESWALKER_KIND,
                other: true,
                ..ObjectTarget::ANY
            })),
            &[Instruction::DESTROY],
        ),
        ActivatedAbility::loyalty(
            1,
            TargetPlan::NONE,
            &[Instruction::create_tokens(
                Card::from_catalogue_id(19449),
                1,
            )],
        ),
        ActivatedAbility::loyalty(
            -3,
            one(TargetRule::CREATURE),
            &[Instruction::DestroyTargetGainLifeEqualToughness],
        ),
        ActivatedAbility::loyalty(
            -8,
            one(TargetRule::OPPONENT),
            &[Instruction::CreateEmblems {
                players: PlayerSet::Targeted,
                factory: Card::from_catalogue_id(19454),
            }],
        ),
    ],
    ..CardRules::EMPTY
};
