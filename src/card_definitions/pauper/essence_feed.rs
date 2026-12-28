pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Player {
            opponent_only: false,
        }),
        &[
            Instruction::LoseLifeScaled(PlayerSet::Targeted, AmountValue::Fixed(3)),
            Instruction::GainLife(PlayerSet::Controller, 3),
            Instruction::CreateTokens {
                token: Card::from_catalogue_id(13274),
                amount: 3,
                tapped: false,
            },
        ],
    ),
    ..CardRules::EMPTY
};
