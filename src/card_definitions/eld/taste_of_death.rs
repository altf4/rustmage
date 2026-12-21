pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::EachPlayerSacrificesCreatures(3),
            Instruction::CreateTokens {
                token: Card(5246),
                amount: 3,
                tapped: false,
            },
        ],
    ),
    ..CardRules::EMPTY
};
