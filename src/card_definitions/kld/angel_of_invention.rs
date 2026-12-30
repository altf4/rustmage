pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    keywords: Keywords::FLYING
        .union(Keywords::VIGILANCE)
        .union(Keywords::LIFELINK),
    triggers: &[TriggeredAbility::enters(&[
        Instruction::may(2),
        Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 2),
        Instruction::Skip(1),
        Instruction::create_tokens(Card::from_catalogue_id(5487), 2),
    ])],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::CreatureGroupBonus {
            filters: &[CreatureFilter::OTHER_YOURS],
            stats: Stats {
                power: 1,
                toughness: 1,
            },
        }],
    }],
    ..CardRules::EMPTY
};
