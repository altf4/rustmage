pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(
            ScalingModifier::attached_creature(StatValue::CONTROLLER_LANDS, 1, 1),
        )],
    }],
    activated: &[
        ActivatedAbility::equip_to(
            generic(3),
            TargetRule::Filtered {
                base: &TargetRule::YOUR_CREATURE,
                predicate: &TargetPredicate::Legendary,
            },
        ),
        ActivatedAbility::equip(generic(7)),
    ],
    ..CardRules::EMPTY
};
