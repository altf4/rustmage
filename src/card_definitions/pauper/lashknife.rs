pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    static_groups: &[
        StaticAbilityGroup {
            line: 2,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::AttachmentKeywords(
                Keywords::FIRST_STRIKE,
            )],
        },
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::SelfAlternativeWithPayment {
                mana: ManaCost::ZERO,
                guard: &StepGuard::ControlsPermanentSubtypeAny(&["Plains"]),
                payment: &AdditionalCost {
                    kind: EffectChoiceKind::TapPermanents(1),
                    filter: SacrificeFilter::CREATURE,
                },
            }],
        },
    ],

    ..CardRules::EMPTY
};
