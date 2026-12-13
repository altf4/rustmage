pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::CreateTokens {
                token: Card::from_catalogue_id(8985),
                amount: 1,
                tapped: false,
            },
            Instruction::Learn,
        ],
    ),
    ..CardRules::EMPTY
};
