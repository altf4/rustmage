pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::CreatureOrVehicle {
            relation: -1,
        })),
        &[Instruction::Destroy],
    ),
    ..CardRules::EMPTY
};
