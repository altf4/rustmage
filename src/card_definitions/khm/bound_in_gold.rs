const RESTRAINT: CombatRestriction = CombatRestriction {
    subject: Subject::Attached,
    attack: true,
    block: true,
    unless: None,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::PERMANENT)),
    aura: Some(AuraSpec {
        kinds: 0,
        relation: CastRelation::Any,
    }),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[
            StaticAbilityFragment::CombatRestriction(RESTRAINT),
            StaticAbilityFragment::AttachedNonmanaActivationsProhibited,
            StaticAbilityFragment::AttachedCannotCrewVehicles,
        ],
    }],
    ..CardRules::EMPTY
};
