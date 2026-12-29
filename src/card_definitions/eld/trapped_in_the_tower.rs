const LOCK: CombatRestriction = CombatRestriction {
    subject: Subject::Attached,
    attack: true,
    block: true,
    unless: None,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::Filtered {
        base: &TargetRule::CREATURE,
        predicate: &TargetPredicate::WithoutKeyword(Keywords::FLYING),
    })),
    aura: Some(AuraSpec::CREATURE),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[
            StaticAbilityFragment::CombatRestriction(LOCK),
            StaticAbilityFragment::AttachedActivationsProhibited,
        ],
    }],
    ..CardRules::EMPTY
};
