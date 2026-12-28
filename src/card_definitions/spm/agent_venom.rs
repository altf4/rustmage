pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::CreatureDies {
            relation: CastRelation::You,
            other: true,
            nontoken: true,
            subtype: None,
        },
        targets: TargetPlan::Single(TargetSpec::NONE),
        program: &[Instruction::draw(1), Instruction::lose_life(1)],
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
    keywords: Keywords::FLASH.union(Keywords::MENACE),
    ..CardRules::EMPTY
};
