pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::Draw(PlayerSet::Controller, 2),
            Instruction::LoseLife(PlayerSet::Controller, 2),
            Instruction::Mill(PlayerSet::Controller, MillAmount::Fixed(2)),
        ],
    ),
    ..CardRules::EMPTY
};
