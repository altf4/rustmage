const PROWESS: TriggeredAbility = TriggeredAbility {
    condition: TriggerCondition::SpellCast {
        relation: CastRelation::You,
        filter: CastFilter::Noncreature,
        ordinal: None,
    },
    targets: TargetPlan::NONE,
    program: &[Instruction::Grow {
        subject: Subject::Source,
        power: 1,
        toughness: 1,
    }],
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    keywords: Keywords::HASTE,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::IntrinsicKeywords(Keywords::HASTE)],
    }],
    triggers: &[PROWESS],
    ..CardRules::EMPTY
};
