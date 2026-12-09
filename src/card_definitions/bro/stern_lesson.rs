pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::Draw(PlayerSet::Controller, 2),
            Instruction::Discard(PlayerSet::Controller, 1),
            Instruction::CreateTokens {
                token: Card(6972),
                amount: 1,
                tapped: true,
            },
        ],
    ),

    ..CardRules::EMPTY
};
