const RESTRICTION: CombatRestriction = CombatRestriction {
    subject: Subject::Attached,
    attack: true,
    block: true,
    unless: None,
};
const AURA_RESTRICTIONS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 1,
    first_layer: AbilityLayer::Rule,
    fragments: &[
        StaticAbilityFragment::CombatRestriction(RESTRICTION),
        StaticAbilityFragment::AttachedNonmanaActivationsProhibited,
    ],
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(object(1 | 16))),
    aura: Some(AuraSpec {
        kinds: 1 | 16,
        relation: CastRelation::Any,
    }),
    static_groups: AURA_RESTRICTIONS,
    ..CardRules::EMPTY
};
