const DISCOUNT: TargetSpellReduction = TargetSpellReduction {
    rule: TargetRule::Object {
        zone: TargetZone::Battlefield,
        kinds: 1,
        relation: -1,
        other: false,
        nonland: false,
        tapped: true,
        min_mana: 0,
        max_mana: u32::MAX,
    },
    discount: generic(2),
};
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Rule,
    fragments: &[StaticAbilityFragment::TargetCostReduction(0, DISCOUNT)],
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::Creature), &[Instruction::Exile]),
    static_groups: GROUPS,
    extras: &CardExtras {
        target_cost_reduction: Some(&DISCOUNT),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
