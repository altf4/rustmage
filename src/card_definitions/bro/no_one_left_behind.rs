pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::in_your_graveyard(CREATURE_KIND)),
        &[Instruction::return_targets(ReturnSpec::OWNER)],
    ),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::TargetCostReduction(
            TargetSpellReduction {
                rule: TargetRule::Object(ObjectTarget {
                    kinds: CREATURE_KIND,
                    max_mana: 3,
                    ..ObjectTarget::YOUR_GRAVEYARD
                }),
                discount: generic(3),
            },
        )],
    }],
    ..CardRules::EMPTY
};
