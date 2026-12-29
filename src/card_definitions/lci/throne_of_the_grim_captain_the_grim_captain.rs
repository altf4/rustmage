pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility::tap(&[Instruction::mill(PlayerSet::Controller, 2)]),
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost {
                    additional: Some(AdditionalCost {
                        kind: EffectChoiceKind::ExileCraftMaterials(
                            CraftMaterials::DistinctSubtypes(&[
                                "Dinosaur", "Merfolk", "Pirate", "Vampire",
                            ]),
                        ),
                        filter: SacrificeFilter {
                            other: true,
                            ..SacrificeFilter::ANY
                        },
                    }),
                    exile_self: true,
                    ..ActivationCost::mana(generic(4))
                },
                &[Instruction::ReturnCraftedSourceTransformed],
            )
        },
    ],
    ..CardRules::EMPTY
};
