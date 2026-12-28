pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::Single(TargetSpec {
            rule: TargetRule::Creature,
            min: 0,
            max: 1,
        }),
        program: &[
            Instruction::Tap,
            Instruction::put_counters(Subject::Targets, CounterKind::Stun, 3),
            Instruction::IfSubject {
                subject: Subject::Targets,
                filter: CreatureFilter::YOURS,
                skip: 1,
            },
            Instruction::draw(2),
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
    keywords: Keywords::REACH,
    ..CardRules::EMPTY
};
