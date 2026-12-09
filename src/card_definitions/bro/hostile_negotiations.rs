pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ExileTopInTwoPiles(3),
            Instruction::LoseLife(PlayerSet::Controller, 3),
        ],
    ),
    ..CardRules::EMPTY
};
