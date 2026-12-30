pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::graveyard(
            CREATURE_KIND | LAND_KIND,
            TargetRelation::Any,
        )),
        &[Instruction::RETURN_TO_HAND, Instruction::gain_life(6)],
    ),
    ..CardRules::EMPTY
};
