pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::LifeGained {
                first_only: false,
                own_turn: false,
            },
            targets: TargetPlan::Single(TargetSpec::NONE),
            program: &[Instruction::put_counters(
                Subject::Source,
                CounterKind::PlusOne,
                2,
            )],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfDiscarded,
            targets: TargetPlan::Single(TargetSpec::NONE),
            program: &[Instruction::gain_life(3)],
        },
    ],
    activated: &[],
    enters: Counters {
        plus_one: 0,
        minus_one: 0,
        stun: 0,
        loyalty: 0,
        lore: 0,
    },
    entry: EntryTapped::Never,
    keywords: Keywords::REACH,
    ..CardRules::EMPTY
};
