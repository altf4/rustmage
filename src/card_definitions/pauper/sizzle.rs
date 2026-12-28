pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::NONE),
        &[Instruction::damage_players(PlayerSet::Opponent, 3)],
    ),
    ..CardRules::EMPTY
};
