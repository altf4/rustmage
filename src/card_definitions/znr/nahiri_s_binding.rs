const COMBAT: CombatRestriction = CombatRestriction {
    subject: Subject::Attached,
    attack: true,
    block: true,
    unless: None,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(object(1 | PLANESWALKER_KIND))),
    aura: Some(AuraSpec {
        kinds: 1 | 64,
        relation: CastRelation::Any,
    }),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[
            StaticAbilityFragment::CombatRestriction(COMBAT),
            StaticAbilityFragment::AttachedActivationsProhibited,
        ],
    }],
    ..CardRules::EMPTY
};
