pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            guard: StepGuard::LostLifeLastTurn,
            event: &TriggerCondition::EACH_UPKEEP,
        },
        &[Instruction::create_tokens(Card::from_catalogue_id(5318), 1)],
    )],
    ..CardRules::EMPTY
};
