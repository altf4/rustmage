pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::DOUBLE_STRIKE,
    // A Dwarf Equipment entering satisfies both "whenever" clauses.
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::enters_you(EntryPredicate::SourceOr(&EntryPredicate::subtypes(&[
                "Dwarf",
            ]))),
            &[Instruction::discard_up_to_draw(1)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::enters_you(EntryPredicate::subtypes(&["Equipment"])),
            &[Instruction::discard_up_to_draw(1)],
        ),
    ],
    ..CardRules::EMPTY
};
