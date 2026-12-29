// Directly authored from the pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    deck_limit: None,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_BEGINNING_OF_COMBAT,
        targets: one(TargetRule::Filtered {
            base: &TargetRule::CREATURE,
            predicate: &TargetPredicate::OtherThanSource,
        }),
        program: &[
            Instruction::grow(Subject::Targets, 2, 2),
            Instruction::RemoveTargetAbilitiesUntilEndOfTurn,
        ],
    }],
    ..CardRules::EMPTY
};
