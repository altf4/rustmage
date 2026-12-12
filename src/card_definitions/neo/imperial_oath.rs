pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::CreateTokens {
                token: Card::from_catalogue_id(7493),
                amount: 3,
                tapped: false,
            },
            Instruction::Scry(3),
        ],
    ),
    ..CardRules::EMPTY
};
