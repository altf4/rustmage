// Directly authored from the pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    deck_limit: None,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfTransforms,
        targets: one(TargetRule::OPPOSING_CREATURE),
        program: &[Instruction::Grow {
            subject: Subject::Targets,
            amount: AmountValue::SourcePower,
            power: 0,
            toughness: -1,
        }],
    }],
    ..CardRules::EMPTY
};
