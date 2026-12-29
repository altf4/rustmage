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
    fragments: &[StaticAbilityFragment::KeywordGrant(
        KeywordGrant::source(Keywords::LIFELINK.union(Keywords::INDESTRUCTIBLE)).when(
            StatValue::AtLeast {
                value: &OTHER_ENCHANTMENTS,
                minimum: 3,
            },
        ),
    )],
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    static_groups: PROTECTION,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::other_enters_you(EntryPredicate::kinds(32)),
        targets: TargetPlan::NONE,
        program: &[Instruction::draw(1)],
    }],
    ..CardRules::EMPTY
};
