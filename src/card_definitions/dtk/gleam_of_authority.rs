pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Modify,
            fragments: &[StaticAbilityFragment::ScalingModifier(
                ScalingModifier::attached(
                    StatValue::ControlledCreatureCountersExceptEnchanted(CounterKind::PlusOne),
                    1,
                    1,
                ),
            )],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Ability,
            fragments: &[
                StaticAbilityFragment::AttachmentKeywords(Keywords::VIGILANCE),
                StaticAbilityFragment::AttachmentActivation {
                    ability: 0,
                    tap_attachment: false,
                },
            ],
        },
    ],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana_and_tap(ManaCost::WHITE),
        &[Instruction::Bolster(AmountValue::Fixed(1))],
    )],
    ..CardRules::EMPTY
};
