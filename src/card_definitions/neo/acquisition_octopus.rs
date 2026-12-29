pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &ActivatedAbility::reconfigure(generic(2)),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
            &[Instruction::draw(1)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::ATTACHED_COMBAT_DAMAGE_TO_PLAYER,
            &[Instruction::draw(1)],
        ),
    ],
    ..CardRules::EMPTY
};
