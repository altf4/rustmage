const RESTRICTION: CombatRestriction = CombatRestriction {
    subject: Subject::Attached,
    attack: true,
    block: true,
    unless: None,
};
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 1,
    first_layer: AbilityLayer::Rule,
    fragments: &[
        StaticAbilityFragment::CombatRestriction(RESTRICTION),
        StaticAbilityFragment::AttachedActivationsProhibited,
    ],
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::NONLAND_PERMANENT)),
    aura: Some(AuraSpec {
        kinds: 0,
        relation: CastRelation::Any,
    }),
    static_groups: GROUPS,
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::OpponentBattlefieldAsSorcery,
        sorcery: true,
        ..ActivatedAbility::untargeted(
            ActivationCost::mana(generic(3)),
            &[Instruction::destroy_permanent(Subject::Source)],
        )
    }],
    ..CardRules::EMPTY
};
