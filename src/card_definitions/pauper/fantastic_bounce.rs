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
    effect: Effect::Spell(
        one(TargetRule::Object {
            zone: TargetZone::Battlefield,
            kinds: 0,
            relation: -1,
            other: false,
            nonland: true,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        }),
        &[
            Instruction::ReturnToHand,
            Instruction::Draw(PlayerSet::Controller, 1),
        ],
    ),
    static_groups: GROUPS,
    extras: &CardExtras {
        static_ability_groups: GROUPS,
        target_cost_reduction: Some(&DISCOUNT),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
