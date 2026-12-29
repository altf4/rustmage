pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &ActivatedAbility::reconfigure(generic(2)),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
            targets: TargetPlan::NONE,
            program: &[Instruction::draw(1)],
        },
        TriggeredAbility {
            condition: TriggerCondition::ATTACHED_COMBAT_DAMAGE_TO_PLAYER,
            targets: TargetPlan::NONE,
            program: &[Instruction::draw(1)],
        },
    ],
    ..CardRules::EMPTY
};
