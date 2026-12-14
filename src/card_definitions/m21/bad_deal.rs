pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::Draw(PlayerSet::Controller, 2),
            Instruction::Discard(PlayerSet::Opponent, 2),
            Instruction::LoseLife(PlayerSet::Each, 2),
        ],
    ),
    ..CardRules::EMPTY
};
