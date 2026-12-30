const MENACE: KeywordGrant = KeywordGrant::matching(
    CreatureFilter::OTHER_YOURS.with_subtype("Ally"),
    Keywords::MENACE,
);
const NONCREATURE_CAST: TriggerCondition = TriggerCondition::SpellCast {
    relation: CastRelation::You,
    filter: CastFilter::Noncreature,
    ordinal: None,
};
const PROWESS: &[Instruction] = &[Instruction::grow(Subject::Source, 1, 1)];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::MENACE,
    triggers: &[
        TriggeredAbility::untargeted(NONCREATURE_CAST, PROWESS),
        TriggeredAbility::untargeted(TriggerCondition::Granted(&NONCREATURE_CAST), PROWESS),
        TriggeredAbility::untargeted(
            NONCREATURE_CAST,
            &[Instruction::create_tokens(Card(5272), 1)],
        ),
    ],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::KeywordGrant(MENACE),
            StaticAbilityFragment::ControlledSubtypeCastTrigger {
                ability: 1,
                other: true,
                subtype: "Ally",
            },
        ],
    }],
    ..CardRules::EMPTY
};
