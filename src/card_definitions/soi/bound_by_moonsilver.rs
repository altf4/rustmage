pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[
            StaticAbilityFragment::ATTACHED_CANT_ATTACK_OR_BLOCK,
            StaticAbilityFragment::EnchantedCreatureCannotTransform,
        ],
    }],
    activated: &[ActivatedAbility {
        sorcery: true,
        once_per_turn: true,
        ..ActivatedAbility::battlefield(
            ActivationCost {
                additional: Some(AdditionalCost::sacrifice(SacrificeFilter {
                    other: true,
                    ..SacrificeFilter::ANY
                })),
                ..ActivationCost::ZERO
            },
            one(TargetRule::CREATURE),
            &[Instruction::AttachSourceAura],
        )
    }],
    ..CardRules::EMPTY
};
