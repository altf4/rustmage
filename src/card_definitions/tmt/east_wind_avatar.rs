pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_OTHER_CREATURE_ENTERS,
        targets: TargetPlan::NONE,
        program: &[Instruction::grow(Subject::Source, 1, 0)],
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
    keywords: Keywords::FLYING.union(Keywords::VIGILANCE),
    ..CardRules::EMPTY
};
