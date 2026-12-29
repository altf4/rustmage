// Direct typed rules from the pinned Oracle and XMage sources.
const MERFOLK: TargetRule = TargetRule::Filtered {
    base: &TargetRule::your_permanent(0),
    predicate: &TargetPredicate::Subtype("Merfolk"),
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),

    triggers: &[TriggeredAbility {
        condition: TriggerCondition::other_enters_you(EntryPredicate::subtypes(&["Merfolk"])),
        targets: one(MERFOLK),
        program: &[Instruction::put_counters(
            Subject::Targets,
            CounterKind::PlusOne,
            1,
        )],
    }],
    ..CardRules::EMPTY
};
