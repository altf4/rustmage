const AURA: AuraSpec = AuraSpec {
    kinds: 0,
    relation: -1,
    bonus: EquipmentSpec {
        stats: Stats {
            power: 0,
            toughness: 0,
        },
        keywords: Keywords::NONE,
    },
};
const RESTRICTION: CombatRestriction = CombatRestriction {
    subject: Subject::Attached,
    attack: true,
    block: true,
    unless: None,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(object(0))),
    aura: Some(AURA),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[
            StaticAbilityFragment::CombatRestriction(0, RESTRICTION),
            StaticAbilityFragment::AttachedCannotCrewVehicles,
            StaticAbilityFragment::AttachedNonmanaActivationsProhibited,
        ],
    }],
    extras: &CardExtras {
        aura: Some(AURA),
        combat_restriction: Some(RESTRICTION),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
