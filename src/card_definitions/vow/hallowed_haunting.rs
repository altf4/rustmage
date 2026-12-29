const GRANT: KeywordGrant = KeywordGrant::matching(
    CreatureFilter::YOURS,
    Keywords::FLYING.union(Keywords::VIGILANCE),
)
.when(StatValue::AtLeast {
    value: &StatValue::Count(CountFilter::controlled(ENCHANTMENT_KIND)),
    minimum: 7,
});
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(GRANT)],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Enchantment,
            ordinal: None,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::create_tokens(Card(7799), 1)],
    }],
    ..CardRules::EMPTY
};
