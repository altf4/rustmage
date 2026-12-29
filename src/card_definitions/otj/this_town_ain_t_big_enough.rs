pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(2, TargetRule::NONLAND_PERMANENT),
        &[Instruction::RETURN_TO_HAND],
    ),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::TargetCostReduction(
            TargetSpellReduction {
                rule: TargetRule::Object(ObjectTarget {
                    nonland: true,
                    ..ObjectTarget::YOURS
                }),
                discount: generic(3),
            },
        )],
    }],
    ..CardRules::EMPTY
};
