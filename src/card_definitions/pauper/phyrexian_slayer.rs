pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfBecomesBlockedByCreatureWithColor(ChoiceColor::White),
        targets: TargetPlan::NONE,
        program: &[Instruction::DestroyEventPermanentWithoutRegeneration],
    }],
    ..CardRules::EMPTY
};
