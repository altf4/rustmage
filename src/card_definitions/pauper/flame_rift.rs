pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::DamagePlayers(PlayerSet::Each, 4)],
    ),
    ..CardRules::EMPTY
};
