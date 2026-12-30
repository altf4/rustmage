pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::InterveningIf {
                guard: StepGuard::ActiveHandEmpty,
                event: &TriggerCondition::EACH_UPKEEP,
            },
            &[Instruction::draw(1), Instruction::lose_life(1)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Madness,
            &[Instruction::OfferMadnessCast(ManaCost::with_symbols(
                1,
                &[ChoiceColor::Black],
            ))],
        ),
    ],
    ..CardRules::EMPTY
};
