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
const ENCHANT: AuraSpec = AuraSpec {
    kinds: 1,
    relation: -1,
    bonus: EquipmentSpec {
        stats: Stats {
            power: 0,
            toughness: 0,
        },
        keywords: Keywords::NONE,
    },
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(TargetPlan::Single(TargetSpec::one(TargetRule::Creature))),
    aura: Some(ENCHANT),
    static_groups: GROUPS,
    extras: &CardExtras {
        aura: Some(ENCHANT),
        static_ability_groups: GROUPS,
        combat_restriction: Some(RESTRICTION),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
