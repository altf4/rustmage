pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::OncePerTurn(&TriggerCondition::TokensEnterOpponent),
            &[Instruction::CreateTappedCopiesOfEntryBatch],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::TokensEnterYou,
            &[Instruction::lose_and_gain_life(1)],
        ),
    ],
    ..CardRules::EMPTY
};
