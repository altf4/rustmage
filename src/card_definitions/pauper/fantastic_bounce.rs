const DISCOUNT: TargetSpellReduction = TargetSpellReduction {
    rule: TargetRule::Object(ObjectTarget {
        kinds: CREATURE_KIND,
        tapped: true,
        ..ObjectTarget::ANY
    }),
    discount: generic(2),
};
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Rule,
    fragments: &[StaticAbilityFragment::TargetCostReduction(DISCOUNT)],
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::NONLAND_PERMANENT),
        &[Instruction::RETURN_TO_HAND, Instruction::draw(1)],
    ),
    static_groups: GROUPS,
    ..CardRules::EMPTY
};
