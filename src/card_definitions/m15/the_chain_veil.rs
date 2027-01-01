pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            guard: StepGuard::NoPlaneswalkerLoyaltyActivatedThisTurn,
            event: &TriggerCondition::YOUR_END_STEP,
        },
        &[Instruction::lose_life(2)],
    )],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana_and_tap(generic(4)),
        &[Instruction::AddPlaneswalkerLoyaltyUseThisTurn],
    )],
    ..CardRules::EMPTY
};
