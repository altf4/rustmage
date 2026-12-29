pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility::TAP_ANY_COLOR,
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost {
                    additional: Some(AdditionalCost {
                        kind: EffectChoiceKind::ExileCraftMaterials(CraftMaterials::Count {
                            minimum: 1,
                            maximum: None,
                        }),
                        filter: SacrificeFilter {
                            other: true,
                            ..SacrificeFilter::ANY
                        },
                    }),
                    exile_self: true,
                    ..ActivationCost::mana(generic(5))
                },
                &[Instruction::ReturnCraftedSourceTransformed],
            )
        },
    ],
    ..CardRules::EMPTY
};
