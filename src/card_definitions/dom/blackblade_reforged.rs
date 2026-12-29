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
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::battlefield(
                ActivationCost::mana(generic(3)),
                one(TargetRule::Filtered {
                    base: &TargetRule::YOUR_CREATURE,
                    predicate: &TargetPredicate::Legendary,
                }),
                &[Instruction::Equip(EquipMode::Standard)],
            )
        },
        ActivatedAbility::equip(generic(7)),
    ],
    ..CardRules::EMPTY
};
