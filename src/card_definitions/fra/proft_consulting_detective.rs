// Directly authored from pinned Oracle and XMage; pending focused validation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::ScryOrSurveil,
        &[
            Instruction::MayPayMana {
                cost: generic(2),
                skip: 2,
            },
            Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 1),
            Instruction::draw(1),
        ],
    )],

    ..CardRules::EMPTY
};
