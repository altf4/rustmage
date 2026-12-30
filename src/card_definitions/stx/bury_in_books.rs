const DISCOUNT: TargetSpellReduction = TargetSpellReduction {
    rule: TargetRule::Filtered {
        base: &TargetRule::CREATURE,
        predicate: &TargetPredicate::Attacking,
    },
    discount: generic(2),
};
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Rule,
    fragments: &[StaticAbilityFragment::TargetCostReduction(DISCOUNT)],
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[Instruction::PutTargetsInLibrary(LibraryPosition::FromTop(
            2,
        ))],
    ),
    static_groups: GROUPS,
    ..CardRules::EMPTY
};
