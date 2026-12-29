pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(19)),
        &[
            Instruction::DESTROY,
            Instruction::damage_players(PlayerSet::Controller, 3),
        ],
    ),
    ..CardRules::EMPTY
};
