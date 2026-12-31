pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 3,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility::loyalty(
            1,
            TargetPlan::NONE,
            &[Instruction::create_tokens(Card::from_catalogue_id(5682), 1)],
        ),
        ActivatedAbility::loyalty(
            -2,
            TargetPlan::NONE,
            &[Instruction::put_group_counters(
                BattlefieldGroup::YOUR_CREATURES,
                CounterKind::PlusOne,
                1,
            )],
        ),
        ActivatedAbility::loyalty(
            -7,
            TargetPlan::NONE,
            &[
                Instruction::RememberCount(AmountValue::Stat(StatValue::CONTROLLER_LANDS)),
                Instruction::GainLife(PlayerSet::Controller, AmountValue::MovedCount),
                Instruction::Draw(PlayerSet::Controller, AmountValue::MovedCount),
            ],
        ),
    ],
    ..CardRules::EMPTY
};
