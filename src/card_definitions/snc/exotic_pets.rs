pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::CreateTokensScaledRememberEntrants {
                token: Card(7232),
                amount: AmountValue::Fixed(2),
                tapped: false,
            },
            Instruction::DistributeCreatureCounterKindsToRememberedEntrants,
        ],
    ),
    ..CardRules::EMPTY
};
