// Direct typed obligations reviewed against complete Oracle and pinned XMage.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CreatureOrVehicle(CastRelation::Any)),
        &[Instruction::DESTROY],
    ),
    ..CardRules::EMPTY
};
