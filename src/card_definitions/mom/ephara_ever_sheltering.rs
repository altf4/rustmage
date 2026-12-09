const OTHER_ENCHANTMENTS: StatValue = StatValue::Count(CountFilter {
    zone: CountZone::Battlefield,
    relation: 0,
    kind: 32,
    exclude: 0,
    subtype: None,
    basic: false,
    other: true,
    cards_only: false,
});
const PROTECTION: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Ability,
    fragments: &[StaticAbilityFragment::SourceConditionalKeywords {
        condition: StatValue::AtLeast {
            value: &OTHER_ENCHANTMENTS,
            minimum: 3,
        },
        keywords: Keywords::LIFELINK.union(Keywords::INDESTRUCTIBLE),
    }],
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    static_groups: PROTECTION,
    extras: &CardExtras {
        static_ability_groups: PROTECTION,
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::PermanentEntersYou {
            kinds: 32,
            nontoken: false,
            subtype: None,
            include_source: false,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::Draw(PlayerSet::Controller, 1)],
    }],
    ..CardRules::EMPTY
};
