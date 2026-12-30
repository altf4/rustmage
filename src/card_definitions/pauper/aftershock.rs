pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(CREATURE_KIND | LAND_KIND | ARTIFACT_KIND)),
        &[
            Instruction::DESTROY,
            Instruction::damage_players(PlayerSet::Controller, 3),
        ],
    ),
    ..CardRules::EMPTY
};
