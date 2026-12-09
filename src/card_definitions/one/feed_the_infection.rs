pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::Draw(PlayerSet::Controller, 3),
            Instruction::LoseLife(PlayerSet::Controller, 3),
            Instruction::LoseLife(PlayerSet::OpponentPoisonAtLeast(3), 3),
        ],
    ),
    ..CardRules::EMPTY
};
