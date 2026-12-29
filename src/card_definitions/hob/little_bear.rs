pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::OTHER_CREATURE_YOU_CONTROL),
        program: &[
            Instruction::Untap(Subject::Targets),
            Instruction::IfSubject {
                subject: Subject::Targets,
                filter: CreatureFilter {
                    subtype: Some("Bear"),
                    ..CreatureFilter::ANY
                },
                skip: 1,
            },
            Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 1),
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
    keywords: Keywords::FLASH,
    ..CardRules::EMPTY
};
