pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::loyalty(
            1,
            one(TargetRule::PLAYER),
            &[
                Instruction::draw(1),
                Instruction::mill(PlayerSet::Targeted, 1),
            ],
        ),
        ActivatedAbility::loyalty(
            0,
            one(TargetRule::PLAYER),
            &[Instruction::mill(PlayerSet::Targeted, 10)],
        ),
        ActivatedAbility::loyalty(
            -7,
            TargetPlan::up_to(usize::MAX, TargetRule::PLAYER),
            &[Instruction::Draw(
                PlayerSet::Targeted,
                AmountValue::Fixed(20),
            )],
        ),
    ],
    extras: &CardExtras {
        starting_loyalty: 4,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
