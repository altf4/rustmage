pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(1 | 64)),
        &[
            Instruction::ExileAllTargets,
            Instruction::CreateTokensFor {
                players: PlayerSet::TargetController,
                token: Card(9835),
                amount: 1,
                tapped: false,
            },
        ],
    ),
    ..CardRules::EMPTY
};
