pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::create_tokens(Card(5252), 2)],
    }],
    activated: &[],
    enters: Counters {
        plus_one: 0,
        minus_one: 0,
        stun: 0,
        loyalty: 0,
        lore: 0,
    },
    entry: EntryTapped::Never,
    keywords: Keywords::NONE,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::CreatureGroupBonus {
                filters: &[CreatureFilter {
                    subtype: Some("Cat"),
                    ..CreatureFilter::OTHER_YOURS
                }],
                stats: Stats {
                    power: 1,
                    toughness: 1,
                },
            },
            StaticAbilityFragment::KeywordGrant(KeywordGrant::matching(
                CreatureFilter {
                    subtype: Some("Cat"),
                    ..CreatureFilter::OTHER_YOURS
                },
                Keywords::LIFELINK,
            )),
        ],
    }],
    ..CardRules::EMPTY
};
