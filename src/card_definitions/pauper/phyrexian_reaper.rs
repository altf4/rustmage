pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfBecomesBlockedByCreatureWithColor(ChoiceColor::Green),
        targets: TargetPlan::NONE,
        program: &[Instruction::DestroyEventPermanentWithoutRegeneration],
    }],
    ..CardRules::EMPTY
};
