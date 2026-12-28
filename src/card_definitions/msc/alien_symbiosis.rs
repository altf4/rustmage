pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::Creature)),
    aura: Some(AuraSpec::CREATURE),
    static_groups: &[
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Type,
            fragments: &[
                StaticAbilityFragment::AttachedSubtype("Symbiote"),
                StaticAbilityFragment::attachment_stats(1, 1),
                StaticAbilityFragment::AttachmentKeywords(Keywords::MENACE),
            ],
        },
        StaticAbilityGroup {
            line: 2,
            first_layer: AbilityLayer::Rule,
            fragments: &[
                StaticAbilityFragment::SelfGraveyardCastWithAdditionalCosts {
                    life: 0,
                    additional: AdditionalCost::DISCARD,
                },
            ],
        },
    ],
    ..CardRules::EMPTY
};
