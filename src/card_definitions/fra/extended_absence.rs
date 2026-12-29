pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE_OR_PLANESWALKER),
        &[
            Instruction::EXILE,
            Instruction::damage_players(PlayerSet::Opponent, 1),
            Instruction::gain_life(1),
        ],
    ),
    ..CardRules::EMPTY
};
