pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::DamagePlayers(PlayerSet::Opponent, 1),
            Instruction::Discard(PlayerSet::Opponent, 1),
            Instruction::Mill(PlayerSet::Opponent, MillAmount::Fixed(1)),
            Instruction::GainLife(PlayerSet::Controller, 1),
        ],
    ),
    ..CardRules::EMPTY
};
