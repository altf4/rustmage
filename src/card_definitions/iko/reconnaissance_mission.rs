pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_CREATURE_COMBAT_DAMAGE_TO_PLAYER,
        &[Instruction::may(1), Instruction::draw(1)],
    )],
    activated: &[ActivatedAbility::cycling(generic(2))],
    ..CardRules::EMPTY
};
