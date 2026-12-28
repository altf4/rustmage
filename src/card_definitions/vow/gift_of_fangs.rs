const AURA_GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 1,
    first_layer: AbilityLayer::Modify,
    fragments: &[
        StaticAbilityFragment::attachment_stats(-2, -2),
        StaticAbilityFragment::AttachmentConditionalBonus {
            condition: StatValue::AttachedPermanentHasSubtype("Vampire"),
            bonus: EquipmentSpec {
                stats: Stats {
                    power: 4,
                    toughness: 4,
                },
                keywords: Keywords::NONE,
            },
        },
    ],
}];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(TargetPlan::Single(TargetSpec::one(TargetRule::Creature))),
    aura: Some(AuraSpec::CREATURE),
    static_groups: AURA_GROUPS,

    ..CardRules::EMPTY
};
