pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::OTHER_CREATURE_YOU_CONTROL),
        program: &[
            Instruction::Untap(Subject::Targets),
            Instruction::IfSubject {
                subject: Subject::Targets,
                filter: CreatureFilter::ANY.with_subtype("Bear"),
                skip: 1,
            },
            Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 1),
        ],
    }],
    keywords: Keywords::FLASH,
    ..CardRules::EMPTY
};
