// Directly authored from the pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    deck_limit: None,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: TargetPlan::up_to(1, TargetRule::OTHER_CREATURE),
        program: &[Instruction::SetBaseStats {
            subject: Subject::Targets,
            power: Some(5),
            toughness: Some(5),
        }],
    }],
    ..CardRules::EMPTY
};
