const DISCOUNT: TargetSpellReduction = TargetSpellReduction {
    rule: TargetRule::Filtered {
        base: &TargetRule::creature_you_control(),
        predicate: &TargetPredicate::Subtype("Hero"),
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
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::creature_you_control()),
            TargetSpec::one(TargetRule::Object {
                zone: TargetZone::Battlefield,
                kinds: 1,
                relation: 1,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            }),
        ]),
        &[Instruction::PowerDamage {
            sources: &[0],
            recipients: CreaturePowerDamageRecipients::TargetGroup(1),
            factor: 2,
        }],
    ),
    static_groups: GROUPS,
    extras: &CardExtras {
        static_ability_groups: GROUPS,
        target_cost_reduction: Some(&DISCOUNT),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
