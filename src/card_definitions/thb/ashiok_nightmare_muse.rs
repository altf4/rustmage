pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::loyalty(
            1,
            TargetPlan::NONE,
            &[Instruction::create_tokens(Card(10351), 1)],
        ),
        ActivatedAbility::loyalty(
            -3,
            one(TargetRule::NONLAND_PERMANENT),
            &[Instruction::ReturnToHandThenOwnerExilesCard],
        ),
        ActivatedAbility::loyalty(
            -7,
            TargetPlan::NONE,
            &[Instruction::CastOpponentFaceUpExileFree(3)],
        ),
    ],
    extras: &CardExtras {
        starting_loyalty: 5,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
