pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::DOUBLE_STRIKE,
    // A Dwarf Equipment entering satisfies both "whenever" clauses.
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::FilteredEntersYou(EntryPredicate::SourceOrSubtypeAny(&[
                "Dwarf",
            ])),
            targets: TargetPlan::NONE,
            program: &[Instruction::DiscardUpToDraw { maximum: 1 }],
        },
        TriggeredAbility {
            condition: TriggerCondition::FilteredEntersYou(EntryPredicate::SubtypeAny(&[
                "Equipment",
            ])),
            targets: TargetPlan::NONE,
            program: &[Instruction::DiscardUpToDraw { maximum: 1 }],
        },
    ],
    ..CardRules::EMPTY
};
