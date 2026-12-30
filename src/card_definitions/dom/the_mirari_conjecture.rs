// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 1 },
            targets: one(TargetRule::in_your_graveyard(INSTANT_KIND)),
            program: &[Instruction::RETURN_TO_HAND],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 2 },
            targets: one(TargetRule::in_your_graveyard(SORCERY_KIND)),
            program: &[Instruction::RETURN_TO_HAND],
        },
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 3 },
            &[Instruction::ScheduleTurnTrigger {
                event: TurnCallbackEvent::InstantSorceryCastThisTurn,
                ability: 3,
                once: false,
            }],
        ),
        TriggeredAbility::DELAYED_SPELL_COPY,
    ],
    ..CardRules::EMPTY
};
