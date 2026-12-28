const RESTRICTION: CombatRestriction = CombatRestriction {
    subject: Subject::Attached,
    attack: false,
    block: true,
    unless: Some(StepGuard::Expression {
        value: StatValue::AttachedToYourPermanent,
        minimum: Some(1),
        maximum: None,
    }),
};
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 1,
    first_layer: AbilityLayer::Modify,
    fragments: &[
        StaticAbilityFragment::AttachmentConditionalBonus {
            condition: StatValue::AttachedToYourPermanent,
            bonus: EquipmentSpec {
                stats: Stats {
                    power: 2,
                    toughness: 2,
                },
                keywords: Keywords::NONE,
            },
        },
        StaticAbilityFragment::CombatRestriction(0, RESTRICTION),
    ],
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(TargetPlan::Single(TargetSpec::one(TargetRule::Creature))),
    aura: Some(AuraSpec::CREATURE),
    static_groups: GROUPS,
    extras: &CardExtras {
        combat_restriction: Some(RESTRICTION),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
