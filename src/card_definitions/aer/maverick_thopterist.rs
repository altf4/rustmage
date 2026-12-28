// Typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::create_tokens(Card::from_catalogue_id(5266), 2)],
    }],
    extras: &CardExtras {
        has_improvise: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
