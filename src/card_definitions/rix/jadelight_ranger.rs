// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::ExploreRepeated {
            subject: Subject::Source,
            amount: AmountValue::Fixed(2),
        }],
    }],
    ..CardRules::EMPTY
};
