pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::YOUR_CREATURE),
            TargetSpec::one(TargetRule::opposing_permanent(
                CREATURE_KIND | PLANESWALKER_KIND,
            )),
        ]),
        &[
            Instruction::grow(Subject::Targets, 1, 1),
            Instruction::power_damage(&[0], 1),
        ],
    ),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::TargetCostReduction(
            TargetSpellReduction {
                rule: TargetRule::Filtered {
                    base: &TargetRule::opposing_permanent(0),
                    predicate: &TargetPredicate::Colors(colors::BLUE),
                },
                discount: generic(3),
            },
        )],
    }],
    extras: &CardExtras {
        uncounterable: true,
        ..CardExtras::EMPTY
    },

    ..CardRules::EMPTY
};
