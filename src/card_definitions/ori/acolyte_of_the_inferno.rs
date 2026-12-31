// Direct typed behavior from the pinned Oracle and XMage sources.
const RENOWN: TriggeredAbility = TriggeredAbility::untargeted(
    TriggerCondition::RENOWN,
    &[
        Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 1),
        Instruction::BecomeRenowned,
    ],
);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    triggers: &[
        RENOWN,
        TriggeredAbility::untargeted(
            TriggerCondition::SelfBecomesBlockedByCreature,
            &[Instruction::DamageToEventObject {
                amount: AmountValue::Fixed(2),
                remember_subtype: None,
            }],
        ),
    ],
    ..CardRules::EMPTY
};
