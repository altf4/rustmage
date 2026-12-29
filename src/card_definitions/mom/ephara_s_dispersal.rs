pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[Instruction::RETURN_TO_HAND, Instruction::surveil(2)],
    ),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::TargetCostReduction(
            TargetSpellReduction {
                rule: TargetRule::Filtered {
                    base: &TargetRule::CREATURE,
                    predicate: &TargetPredicate::Attacking,
                },
                discount: ManaCost {
                    colored: [0; 6],
                    generic: 2,
                },
            },
        )],
    }],
    ..CardRules::EMPTY
};
