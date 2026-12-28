const LOCK: CombatRestriction = CombatRestriction {
    subject: Subject::Attached,
    attack: true,
    block: true,
    unless: None,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::Filtered {
        base: &TargetRule::Creature,
        predicate: &TargetPredicate::WithoutKeyword(Keywords::FLYING),
    })),
    aura: Some(AuraSpec::CREATURE),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[
            StaticAbilityFragment::CombatRestriction(0, LOCK),
            StaticAbilityFragment::AttachedActivationsProhibited,
        ],
    }],
    extras: &CardExtras {
        combat_restriction: Some(LOCK),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
