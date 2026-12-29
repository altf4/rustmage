const SPACECRAFT: TargetRule = TargetRule::Filtered {
    base: &TargetRule::PERMANENT,
    predicate: &TargetPredicate::Subtype("Spacecraft"),
};
const REDUCTION: TargetSpellReduction = TargetSpellReduction {
    rule: TargetRule::Filtered {
        base: &TargetRule::CREATURE,
        predicate: &TargetPredicate::Attacking,
    },
    discount: ManaCost {
        colored: [0; 6],
        generic: 1,
    },
};
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Rule,
    fragments: &[StaticAbilityFragment::TargetCostReduction(REDUCTION)],
}];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Union(&[TargetRule::CREATURE, SPACECRAFT])),
        &[Instruction::OwnerLibrary],
    ),
    static_groups: GROUPS,
    ..CardRules::EMPTY
};
