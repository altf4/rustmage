pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 1 },
            &[
                Instruction::create_tokens(Card::from_catalogue_id(5616), 1),
                Instruction::gain_life(2),
            ],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 2 },
            &[Instruction::ScheduleTurnTrigger {
                event: TurnCallbackEvent::ControlledCreatureCombatDamagePlayerCohort(
                    Keywords::FLYING,
                ),
                ability: 3,
                once: false,
            }],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 3 },
            &[Instruction::ChooseOutsideCardToLibraryTop],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::DelayedTargetEvent,
            &[Instruction::LookEventPlayerHand, Instruction::draw(1)],
        ),
    ],
    ..CardRules::EMPTY
};
