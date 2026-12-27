pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::CreateTokens {
            token: Card::from_catalogue_id(15267),
            amount: 1,
            tapped: false,
        }],
    ),
    keywords: Keywords::REBOUND,
    ..CardRules::EMPTY
};
