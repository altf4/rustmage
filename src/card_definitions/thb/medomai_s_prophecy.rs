pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 1 },
            &[Instruction::scry(2)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 2 },
            &[
                Instruction::ChooseCardName { nonland: false },
                Instruction::LinkChosenCardName,
            ],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 3 },
            &[Instruction::ScheduleTurnTrigger {
                event: TurnCallbackEvent::FirstCastWithLinkedName,
                ability: 4,
                once: true,
            }],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 4 },
            &[Instruction::LookAtLibraryTops(PlayerSet::Each)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::DelayedTargetEvent,
            &[Instruction::draw(2)],
        ),
    ],
    ..CardRules::EMPTY
};
