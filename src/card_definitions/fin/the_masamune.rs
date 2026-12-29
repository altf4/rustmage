// Direct typed behavior from the paired Oracle and pinned XMage sources.
const STATIC: &[StaticAbilityGroup] = &[
    StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::AttachmentAttackingKeywords(Keywords::FIRST_STRIKE),
            StaticAbilityFragment::AttachedAttackerMustBeBlocked,
        ],
    },
    StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::AdditionalTriggers {
            scope: AdditionalTriggerScope::EquippedCreatureAndOwnedEmblemDeath,
            condition: StatValue::Fixed(1),
        }],
    },
];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: STATIC,
    activated: &[ActivatedAbility::equip(generic(2))],
    ..CardRules::EMPTY
};
