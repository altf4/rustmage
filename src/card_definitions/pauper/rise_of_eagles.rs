pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::CreateTokens {
                token: Card::from_catalogue_id(15268),
                amount: 2,
                tapped: false,
            },
            Instruction::Scry(1),
        ],
    ),
    ..CardRules::EMPTY
};
