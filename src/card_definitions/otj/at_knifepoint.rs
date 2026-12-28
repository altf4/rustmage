const fn first_strike(subtype: &'static str) -> KeywordGrant {
    KeywordGrant {
        condition: None,
        requires_life_gain: false,
        filter: CreatureFilter {
            subtype: Some(subtype),
            ..CreatureFilter::YOURS
        },
        source_only: false,
        own_turn: true,
        keywords: Keywords::FIRST_STRIKE,
    }
}
const GRANTS: &[KeywordGrant] = &[
    first_strike(OUTLAW_SUBTYPES[0]),
    first_strike(OUTLAW_SUBTYPES[1]),
    first_strike(OUTLAW_SUBTYPES[2]),
    first_strike(OUTLAW_SUBTYPES[3]),
    first_strike(OUTLAW_SUBTYPES[4]),
];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::KeywordGrant(GRANTS[0]),
            StaticAbilityFragment::KeywordGrant(GRANTS[1]),
            StaticAbilityFragment::KeywordGrant(GRANTS[2]),
            StaticAbilityFragment::KeywordGrant(GRANTS[3]),
            StaticAbilityFragment::KeywordGrant(GRANTS[4]),
        ],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::OncePerTurn(&TriggerCondition::CommittedCrime),
        targets: TargetPlan::NONE,
        program: &[Instruction::create_tokens(Card::from_catalogue_id(5612), 1)],
    }],
    ..CardRules::EMPTY
};
