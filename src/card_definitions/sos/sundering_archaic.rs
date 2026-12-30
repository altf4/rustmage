// Directly authored from the complete pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::ManaValueAtMost {
            base: &TargetRule::Object(ObjectTarget {
                nonland: true,
                ..ObjectTarget::OPPONENTS
            }),
            amount: AmountValue::ColorsSpent,
            maximum: None,
        }),
        program: &[Instruction::EXILE],
    }],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(generic(2)),
        one(TargetRule::graveyard(0, TargetRelation::Any)),
        &[Instruction::PutTargetsInLibrary(LibraryPosition::Bottom)],
    )],
    ..CardRules::EMPTY
};
