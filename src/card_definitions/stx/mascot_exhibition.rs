pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::CreateTokens {
                token: Card::from_catalogue_id(8984),
                amount: 1,
                tapped: false,
            },
            Instruction::CreateTokens {
                token: Card::from_catalogue_id(5472),
                amount: 1,
                tapped: false,
            },
            Instruction::CreateTokens {
                token: Card::from_catalogue_id(8983),
                amount: 1,
                tapped: false,
            },
        ],
    ),
    ..CardRules::EMPTY
};
