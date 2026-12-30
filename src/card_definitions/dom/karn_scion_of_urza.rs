pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 5,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility::loyalty(
            1,
            TargetPlan::NONE,
            &[Instruction::OpponentChoosesRevealedTopTwo(
                CounterKind::Silver,
            )],
        ),
        ActivatedAbility::loyalty(
            -1,
            TargetPlan::NONE,
            &[Instruction::ReturnOwnedCounteredExileToHand(
                CounterKind::Silver,
            )],
        ),
        ActivatedAbility::loyalty(
            -2,
            TargetPlan::NONE,
            &[Instruction::create_tokens(Card(5345), 1)],
        ),
    ],
    ..CardRules::EMPTY
};
