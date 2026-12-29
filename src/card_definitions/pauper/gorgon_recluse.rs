pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::SelfBlocksOrBecomesBlockedByCreatureWithoutColor(ChoiceColor::Black),
            &[Instruction::ScheduleStepWithEventObject {
                step: TriggerStep::EndCombat,
                ability: 1,
            }],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Reflexive,
            &[Instruction::destroy_permanent(Subject::Event)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Madness,
            &[Instruction::OfferMadnessCast(ManaCost::with_symbols(
                0,
                &[ChoiceColor::Black; 2],
            ))],
        ),
    ],
    ..CardRules::EMPTY
};
