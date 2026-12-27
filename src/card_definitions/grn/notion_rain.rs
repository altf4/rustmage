pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::Surveil(2),
            Instruction::Draw(PlayerSet::Controller, 2),
            Instruction::DamagePlayers(PlayerSet::Controller, 2),
        ],
    ),
    ..CardRules::EMPTY
};
