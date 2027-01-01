pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::CreatureCardEntersOpponentGraveyard,
        &[Instruction::gain_life(1)],
    )],
    ..CardRules::EMPTY
};
