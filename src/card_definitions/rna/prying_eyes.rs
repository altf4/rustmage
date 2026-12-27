pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::Draw(PlayerSet::Controller, 4),
            Instruction::Discard(PlayerSet::Controller, 2),
        ],
    ),
    ..CardRules::EMPTY
};
