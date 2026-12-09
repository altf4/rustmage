pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ControlledCreaturesWithCounterBonus {
            kind: CounterKind::Oil,
            stats: Stats {
                power: 1,
                toughness: 1,
            },
        }],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::FilteredEntersYou(EntryPredicate::CreatureWithCounter(
            CounterKind::Oil,
        )),
        targets: TargetPlan::NONE,
        program: &[
            Instruction::IfSubjectHasCounter {
                subject: Subject::Entering,
                kind: CounterKind::Oil,
                skip: 1,
            },
            Instruction::PutCounters {
                subject: Subject::Entering,
                kind: CounterKind::Oil,
                amount: 1,
            },
        ],
    }],
    ..CardRules::EMPTY
};
