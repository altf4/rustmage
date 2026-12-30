const TOKENS: CreatureFilter = CreatureFilter {
    tokens: Some(true),
    ..CreatureFilter::YOURS
};
const LIFELINK: KeywordGrant = KeywordGrant::matching(TOKENS, Keywords::LIFELINK);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::CreatureGroupBonus {
                filters: &[TOKENS],
                stats: Stats {
                    power: 1,
                    toughness: 0,
                },
            },
            StaticAbilityFragment::KeywordGrant(LIFELINK),
        ],
    }],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_END_STEP,
        &[Instruction::create_tokens(Card::from_catalogue_id(5477), 1)],
    )],
    ..CardRules::EMPTY
};
