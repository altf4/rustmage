const BONUS: EquipmentSpec = EquipmentSpec {
    stats: Stats {
        power: 0,
        toughness: 0,
    },
    keywords: Keywords::NONE,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(object(17))),
    aura: Some(AuraSpec {
        kinds: 17,
        relation: -1,
        bonus: BONUS,
    }),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[
            StaticAbilityFragment::AttachedUntap(UntapRestriction::ControllerStep),
            StaticAbilityFragment::AttachedActivationsProhibited,
        ],
    }],

    ..CardRules::EMPTY
};
