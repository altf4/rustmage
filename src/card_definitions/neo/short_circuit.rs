const AURA: AuraSpec = AuraSpec {
    kinds: CREATURE_KIND | ARTIFACT_KIND,
    relation: CastRelation::Any,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::ARTIFACT_OR_CREATURE)),
    aura: Some(AURA),
    keywords: Keywords::FLASH,
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::RemoveAttachedKeywordsIf {
                condition: StatValue::AttachedPermanentIsCreature,
                keywords: Keywords::FLYING,
            },
            StaticAbilityFragment::AttachmentConditionalBonus {
                condition: StatValue::AttachedPermanentIsCreature,
                bonus: EquipmentSpec {
                    stats: Stats {
                        power: -3,
                        toughness: 0,
                    },
                    keywords: Keywords::NONE,
                },
            },
        ],
    }],
    ..CardRules::EMPTY
};
