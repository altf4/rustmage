pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfBlocksOrBecomesBlockedByCreature,
        &[Instruction::DamageToEventObjectAndController {
            permanent: 3,
            controller: 3,
        }],
    )],
    ..CardRules::EMPTY
};
