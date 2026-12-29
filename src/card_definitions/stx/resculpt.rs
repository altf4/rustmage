pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(1 | 16)),
        &[
            Instruction::EXILE,
            Instruction::CreateTokens {
                players: PlayerSet::TargetController,
                token: Card::from_catalogue_id(8983),
                amount: AmountValue::Fixed(1),
                tapped: false,
            },
        ],
    ),
    ..CardRules::EMPTY
};
