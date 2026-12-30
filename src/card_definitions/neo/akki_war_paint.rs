const ENCHANT: AuraSpec = AuraSpec {
    kinds: CREATURE_KIND | ARTIFACT_KIND,
    relation: CastRelation::Any,
};
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 1,
    first_layer: AbilityLayer::Modify,
    fragments: &[StaticAbilityFragment::AttachmentConditionalBonus {
        condition: StatValue::AttachedPermanentIsCreature,
        bonus: EquipmentSpec {
            stats: Stats {
                power: 2,
                toughness: 1,
            },
            keywords: Keywords::NONE,
        },
    }],
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::ARTIFACT_OR_CREATURE)),
    aura: Some(ENCHANT),
    static_groups: GROUPS,
    ..CardRules::EMPTY
};
