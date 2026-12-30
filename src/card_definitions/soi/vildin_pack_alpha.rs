pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::enters_you(EntryPredicate::Permanent {
                kinds: 0,
                subtypes: &["Werewolf"],
                tokens: None,
            }),
            &[
                Instruction::may_if(OptionalCondition::TransformableEnteringPermanent, 1),
                Instruction::TransformEnteringPermanent,
            ],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::InterveningIf {
                guard: StepGuard::AnyPlayerCastAtLeastTwoSpellsLastTurn,
                event: &TriggerCondition::EACH_UPKEEP,
            },
            &[Instruction::TransformSource],
        ),
    ],
    ..CardRules::EMPTY
};
