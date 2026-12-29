// Directly authored from the paired complete Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::tap(&[Instruction::CreateTokenChoice(&[
            Card(5346),
            Card(5296),
            Card(5246),
        ])]),
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost {
                    additional: Some(AdditionalCost {
                        kind: EffectChoiceKind::SacrificeDifferentNames(3),
                        filter: SacrificeFilter {
                            tokens: Some(true),
                            ..SacrificeFilter::ARTIFACT
                        },
                    }),
                    tap: true,
                    ..ActivationCost::mana(generic(3))
                },
                &[Instruction::search(SearchSpec::to_battlefield(
                    SearchFilter::Artifact,
                    1,
                    false,
                ))],
            )
        },
    ],
    ..CardRules::EMPTY
};
