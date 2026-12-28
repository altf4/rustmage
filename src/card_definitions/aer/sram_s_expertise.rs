pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::CreateTokens {
                token: Card(5487),
                amount: 3,
                tapped: false,
            },
            Instruction::CastHandFreeUpToCardManaValue(AmountValue::Fixed(3)),
        ],
    ),
    ..CardRules::EMPTY
};
