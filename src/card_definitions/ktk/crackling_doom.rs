pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::damage_players(PlayerSet::Opponent, 2),
            Instruction::SacrificeGreatestPower(PlayerSet::Opponent),
        ],
    ),
    ..CardRules::EMPTY
};
