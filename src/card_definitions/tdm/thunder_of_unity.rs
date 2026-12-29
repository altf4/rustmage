// Source-audited direct typed definition; see paired provenance.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 1 },
            &[Instruction::draw(2), Instruction::lose_life(2)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 2 },
            &[Instruction::ScheduleTurnTrigger {
                event: TurnCallbackEvent::CreatureEntry,
                ability: 3,
                once: false,
            }],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 3 },
            &[Instruction::ScheduleTurnTrigger {
                event: TurnCallbackEvent::CreatureEntry,
                ability: 3,
                once: false,
            }],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::DelayedTargetEvent,
            &[
                Instruction::LoseLife(PlayerSet::Opponent, AmountValue::Fixed(1)),
                Instruction::gain_life(1),
            ],
        ),
    ],
    ..CardRules::EMPTY
};
