pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::SPELL),
        &[
            Instruction::Counter,
            Instruction::damage_players(PlayerSet::TargetController, 2),
        ],
    ),
    ..CardRules::EMPTY
};
