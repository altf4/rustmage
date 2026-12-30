const AURA: AuraSpec = AuraSpec {
    kinds: 0,
    relation: CastRelation::Any,
};
const RESTRICTION: CombatRestriction = CombatRestriction {
    subject: Subject::Attached,
    attack: true,
    block: true,
    unless: None,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::PERMANENT)),
    aura: Some(AURA),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[
            StaticAbilityFragment::CombatRestriction(RESTRICTION),
            StaticAbilityFragment::AttachedCannotCrewVehicles,
            StaticAbilityFragment::AttachedNonmanaActivationsProhibited,
        ],
    }],
    ..CardRules::EMPTY
};
