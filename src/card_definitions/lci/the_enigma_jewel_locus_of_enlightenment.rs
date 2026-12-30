// Authored from pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    entry: EntryTapped::Always,
    activated: &[
        ActivatedAbility::TAP_TWO_COLORLESS_FOR_ACTIVATIONS,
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
    extras: &CardExtras::TRANSFORMING,
    ..CardRules::EMPTY
};
