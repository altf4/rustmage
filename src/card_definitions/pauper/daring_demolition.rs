pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CreatureOrVehicle(CastRelation::Any)),
        &[Instruction::Destroy],
    ),
    ..CardRules::EMPTY
};
