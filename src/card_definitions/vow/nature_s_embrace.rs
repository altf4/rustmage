const ENCHANT: AuraSpec = AuraSpec {
    kinds: CREATURE_KIND | LAND_KIND,
    relation: CastRelation::Any,
};
const GROUPS: &[StaticAbilityGroup] = &[
    StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::attached_mana(
            LAND_KIND,
            ManaProduction::any_color(2),
        )],
    },
    StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::AttachmentConditionalBonus {
            condition: StatValue::AttachedPermanentIsCreature,
            bonus: EquipmentSpec {
                stats: Stats {
                    power: 2,
                    toughness: 2,
                },
                keywords: Keywords::NONE,
            },
        }],
    },
];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(object(CREATURE_KIND | LAND_KIND))),
    aura: Some(ENCHANT),
    static_groups: GROUPS,
    ..CardRules::EMPTY
};
