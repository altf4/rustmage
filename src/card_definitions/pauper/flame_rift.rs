pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::damage_players(PlayerSet::Each, 4)],
    ),
    ..CardRules::EMPTY
};
