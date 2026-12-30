// Direct typed behavior from the paired Oracle and pinned XMage sources.

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 4,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility::loyalty(
            1,
            one(TargetRule::PLAYER),
            &[Instruction::LoseLife(
                PlayerSet::Targeted,
                AmountValue::Fixed(2),
            )],
        ),
        ActivatedAbility::loyalty(
            -1,
            one(TargetRule::in_your_graveyard(CREATURE_KIND)),
            &[Instruction::RETURN_TO_HAND],
        ),
        ActivatedAbility::loyalty(
            -7,
            TargetPlan::up_to(2, TargetRule::CREATURE),
            &[
                Instruction::DESTROY,
                Instruction::ChooseGraveyardReturnFromEitherUpTo(2),
            ],
        ),
    ],
    ..CardRules::EMPTY
};
