pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::enters(&[Instruction::sacrifice(
            PlayerSet::Opponent,
            SacrificeFilter::CREATURE,
            1,
        )]),
        TriggeredAbility::untargeted(
            TriggerCondition::InterveningIf {
                guard: StepGuard::PlaneswalkerEnteredThisTurn,
                event: &TriggerCondition::EACH_END_STEP,
            },
            &[Instruction::create_tokens(Card::from_catalogue_id(5258), 1)],
        ),
    ],
    ..CardRules::EMPTY
};
