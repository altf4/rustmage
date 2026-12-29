// Direct typed behavior from the paired Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::enters(&Instruction::may_discard_to_draw(
        1, 2,
    ))],
    activated: &[ActivatedAbility {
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
                        subtype: Some("Dinosaur"),
                        ..SacrificeFilter::ANY
                    },
                }),
                exile_self: true,
                ..ActivationCost::mana(ManaCost::with_symbols(4, &[ChoiceColor::Red]))
            },
            &[Instruction::ReturnCraftedSourceTransformed],
        )
    }],
    extras: &CardExtras {
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
