pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::NONE),
        &[Instruction::DamagePlayers(PlayerSet::Opponent, 3)],
    ),
    ..CardRules::EMPTY
};
