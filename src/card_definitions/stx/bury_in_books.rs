const DISCOUNT: TargetSpellReduction = TargetSpellReduction {
    rule: TargetRule::Filtered {
        base: &TargetRule::Creature,
        predicate: &TargetPredicate::Attacking,
    },
    discount: ManaCost {
        generic: 2,
        colored: [0; 6],
    },
};
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Rule,
    fragments: &[StaticAbilityFragment::TargetCostReduction(0, DISCOUNT)],
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[Instruction::OwnerLibraryNthFromTop(2)],
    ),
    static_groups: GROUPS,
    extras: &CardExtras {
        target_cost_reduction: Some(&DISCOUNT),
        static_ability_groups: GROUPS,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
