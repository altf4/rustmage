pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Union(&[
            TargetRule::CreatureOrVehicle(CastRelation::Any),
            TargetRule::Filtered {
                base: &TargetRule::LAND,
                predicate: &TargetPredicate::Nonbasic,
            },
        ])),
        &[Instruction::EXILE, Instruction::scry(1)],
    ),
    ..CardRules::EMPTY
};
