pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::TAP_ANY_COLOR,
        ActivatedAbility::untargeted(
            ActivationCost {
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::TapPermanents(1),
                    filter: SacrificeFilter {
                        kinds: ARTIFACT_KIND,
                        ..SacrificeFilter::OTHER_CREATURE
                    },
                }),
                ..ActivationCost::mana_and_tap(generic(1))
            },
            &[Instruction::draw(1), Instruction::discard(1)],
        ),
    ],
    ..CardRules::EMPTY
};
