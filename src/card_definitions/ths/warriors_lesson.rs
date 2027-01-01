pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(2, TargetRule::YOUR_CREATURE),
        &[Instruction::GrantTargetTriggerUntilEndOfTurn(0)],
    ),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Granted(&TriggerCondition::COMBAT_DAMAGE_TO_PLAYER),
        &[Instruction::draw(1)],
    )],
    ..CardRules::EMPTY
};
