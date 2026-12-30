pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::YOUR_UPKEEP,
            &[
                Instruction::may(1),
                Instruction::mill(PlayerSet::Controller, 2),
            ],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::OncePerTurn(&TriggerCondition::InterveningIf {
                guard: StepGuard::YourTurn,
                event: &TriggerCondition::CreatureCardsEnterYourGraveyard,
            }),
            &[Instruction::create_tokens(Card::from_catalogue_id(5249), 1)],
        ),
    ],
    ..CardRules::EMPTY
};
