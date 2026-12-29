pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(CREATURE_KIND | LAND_KIND | ARTIFACT_KIND)),
        &[
            Instruction::may(1),
            Instruction::TapOrUntap,
            Instruction::draw(1),
        ],
    ),
    ..CardRules::EMPTY
};
