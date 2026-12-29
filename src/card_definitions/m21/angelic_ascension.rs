pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE_OR_PLANESWALKER),
        &[
            Instruction::EXILE,
            Instruction::CreateTokens {
                players: PlayerSet::TargetController,
                token: Card(9835),
                amount: AmountValue::Fixed(1),
                tapped: false,
            },
        ],
    ),
    ..CardRules::EMPTY
};
