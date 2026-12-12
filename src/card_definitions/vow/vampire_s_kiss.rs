pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Player {
            opponent_only: false,
        })),
        &[
            Instruction::LoseLife(PlayerSet::Targeted, 2),
            Instruction::GainLife(PlayerSet::Controller, 2),
            Instruction::CreateTokens {
                token: Card::from_catalogue_id(5346),
                amount: 2,
                tapped: false,
            },
        ],
    ),
    ..CardRules::EMPTY
};
