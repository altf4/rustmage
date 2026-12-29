// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::attack_with(2, AttackerFilter::Subtype("Spider")),
            &[Instruction::put_counters(
                Subject::Source,
                CounterKind::PlusOne,
                1,
            )],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::SourceDealtDamageAtLeast(4),
            &[Instruction::exile_and_play_through_next_turn(1)],
        ),
    ],
    ..CardRules::EMPTY
};
