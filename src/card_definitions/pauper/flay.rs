pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Player {
            opponent_only: false,
        }),
        &[
            Instruction::DiscardRandom(PlayerSet::Targeted, 1),
            Instruction::MayPayCostsFor {
                players: PlayerSet::Targeted,
                costs: &[ResolutionCost {
                    mana: generic(1),
                    ..ResolutionCost::FREE
                }],
                skip: 1,
            },
            Instruction::Skip(1),
            Instruction::DiscardRandom(PlayerSet::Targeted, 1),
        ],
    ),
    ..CardRules::EMPTY
};
