pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CreatureOrVehicle(CastRelation::Opponent)),
        &[Instruction::RETURN_TO_HAND, Instruction::draw(1)],
    ),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::TargetCostReduction(
            TargetSpellReduction {
                rule: TargetRule::Object(ObjectTarget {
                    min_mana: 1,
                    max_mana: 1,
                    ..ObjectTarget::ANY
                }),
                discount: generic(2),
            },
        )],
    }],
    ..CardRules::EMPTY
};
