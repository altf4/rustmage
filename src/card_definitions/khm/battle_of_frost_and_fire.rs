pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 1 },
            &[Instruction::DamageCreaturesWithoutSubtypeAndPlaneswalkers {
                subtype: "Giant",
                amount: 4,
            }],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 2 },
            &[Instruction::scry(3)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 3 },
            &[Instruction::ScheduleTurnTrigger {
                event: TurnCallbackEvent::SpellCastManaValueAtLeast(5),
                ability: 3,
                once: false,
            }],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::DelayedTargetEvent,
            &[Instruction::draw(2), Instruction::discard(1)],
        ),
    ],
    ..CardRules::EMPTY
};
