// Directly authored from the pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    deck_limit: None,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_UPKEEP,
        targets: TargetPlan::NONE,
        program: &[Instruction::PutHandFiltered {
            filter: SearchFilter::Kinds(1 | 2 | 16 | 32 | 64 | 256),
            skip: 0,
        }],
    }],
    ..CardRules::EMPTY
};
