pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_UPKEEP,
        &[Instruction::gain_life(1)],
    )],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(generic(3)).with_self_sacrifice(),
        &[Instruction::draw(1)],
    )],
    ..CardRules::EMPTY
};
