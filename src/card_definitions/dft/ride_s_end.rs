pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CreatureOrVehicle(CastRelation::Any)),
        &[Instruction::EXILE],
    ),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::TargetCostReduction(
            TargetSpellReduction {
                rule: TargetRule::Object(ObjectTarget {
                    tapped: true,
                    ..ObjectTarget::ANY
                }),
                discount: generic(3),
            },
        )],
    }],
    ..CardRules::EMPTY
};
