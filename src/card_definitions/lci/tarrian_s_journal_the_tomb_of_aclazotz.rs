const OTHER_ARTIFACT_OR_CREATURE: SacrificeFilter = SacrificeFilter {
    kinds: CREATURE_KIND | ARTIFACT_KIND,
    ..SacrificeFilter::OTHER_CREATURE
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost {
                    additional: Some(AdditionalCost::sacrifice(OTHER_ARTIFACT_OR_CREATURE)),
                    ..ActivationCost::TAP
                },
                &[Instruction::draw(1)],
            )
        },
        ActivatedAbility::untargeted(
            ActivationCost {
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::DiscardHand,
                    filter: SacrificeFilter {
                        kinds: 0,
                        other: false,
                        ..OTHER_ARTIFACT_OR_CREATURE
                    },
                }),
                ..ActivationCost::mana_and_tap(generic(2))
            },
            &[Instruction::TransformSource],
        ),
    ],
    extras: &CardExtras::TRANSFORMING,
    ..CardRules::EMPTY
};
