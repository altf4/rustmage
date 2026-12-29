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
        guard: ActivationGuard::Always,
        exhaust: false,
        cycling: false,
        once_per_turn: false,
        sorcery: true,
        cost: ActivationCost {
            generic: 3,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::DestroySource],
    }],
    ..CardRules::EMPTY
};
