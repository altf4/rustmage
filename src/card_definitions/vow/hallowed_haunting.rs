const GRANT: KeywordGrant = KeywordGrant {
    condition: Some(StatValue::AtLeast {
        value: &StatValue::Count(CountFilter {
            zone: CountZone::Battlefield,
            relation: 0,
            kind: 32,
            exclude: 0,
            subtype: None,
            basic: false,
            other: false,
            cards_only: false,
        }),
        minimum: 7,
    }),
    requires_life_gain: false,
    filter: CreatureFilter::YOURS,
    own_turn: false,
    source_only: false,
    keywords: Keywords::FLYING.union(Keywords::VIGILANCE),
};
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
