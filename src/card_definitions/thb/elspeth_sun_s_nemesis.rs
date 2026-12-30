pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::loyalty(
            -1,
            TargetPlan::up_to(2, TargetRule::YOUR_CREATURE),
            &[Instruction::grow(Subject::Targets, 2, 1)],
        ),
        ActivatedAbility::loyalty(
            -2,
            TargetPlan::NONE,
            &[Instruction::create_tokens(Card(5241), 2)],
        ),
        ActivatedAbility::loyalty(-3, TargetPlan::NONE, &[Instruction::gain_life(5)]),
    ],
    extras: &CardExtras {
        starting_loyalty: 5,
        escape_cost: Some((ManaCost::with_symbols(4, &[ChoiceColor::White; 2]), 4)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
