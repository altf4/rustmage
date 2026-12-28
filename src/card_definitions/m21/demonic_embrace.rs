pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::Creature)),
    aura: Some(AuraSpec::CREATURE),
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Type,
            fragments: &[
                StaticAbilityFragment::AttachedSubtype("Demon"),
                StaticAbilityFragment::AttachmentKeywords(Keywords::FLYING),
                StaticAbilityFragment::attachment_stats(3, 1),
            ],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Rule,
            fragments: &[
                StaticAbilityFragment::SelfGraveyardCastWithAdditionalCosts {
                    life: 3,
                    additional: AdditionalCost::DISCARD,
                },
            ],
        },
    ],
    ..CardRules::EMPTY
};
