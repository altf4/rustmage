// Authored from pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    entry: EntryTapped::Always,
    activated: &[
        ActivatedAbility::tap(&[Instruction::AddMana(ManaProduction::Tagged {
            production: &ManaProduction::colorless(2),
            quality: &ManaQuality::restricted(ManaRestriction::AbilityActivation),
        })]),
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost {
                    additional: Some(AdditionalCost {
                        kind: EffectChoiceKind::ExileCraftNonlands(4),
                        filter: SacrificeFilter {
                            nonland: true,
                            other: true,
                            ..SacrificeFilter::ANY
                        },
                    }),
                    exile_self: true,
                    ..ActivationCost::mana(ManaCost::with_symbols(8, &[ChoiceColor::Blue]))
                },
                &[Instruction::ReturnCraftedSourceTransformed],
            )
        },
    ],
    extras: &CardExtras {
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
