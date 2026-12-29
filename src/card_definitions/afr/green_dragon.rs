pub(in crate::cards) const RULES: CardRules = CardRules {
    keywords: Keywords::FLYING,
    effect: Effect::Creature(4, 4),
    triggers: &[
        TriggeredAbility::enters(&[Instruction::ScheduleTurnTrigger {
            event: TurnCallbackEvent::OpponentCreatureDealtDamage,
            ability: 1,
            once: false,
        }]),
        TriggeredAbility::untargeted(
            TriggerCondition::Reflexive,
            &[Instruction::destroy_permanent(Subject::Event)],
        ),
    ],
    ..CardRules::EMPTY
};
