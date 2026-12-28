pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(7, 7),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Ward,
        targets: TargetPlan::Single(TargetSpec::NONE),
        program: &[
            Instruction::MayPayOpponentLife { amount: 7, skip: 2 },
            Instruction::LoseLife(PlayerSet::Opponent, 7),
            Instruction::Skip(1),
            Instruction::CounterRelated,
        ],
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
    keywords: Keywords::REACH
        .union(Keywords::VIGILANCE)
        .union(Keywords::LIFELINK)
        .union(Keywords::TRAMPLE)
        .union(Keywords::FIRST_STRIKE)
        .union(Keywords::MENACE),
    ..CardRules::EMPTY
};
