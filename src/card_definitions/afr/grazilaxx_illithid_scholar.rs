pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::ControlledCreatureBecomesBlocked,
            targets: TargetPlan::NONE,
            program: &[Instruction::may(1), Instruction::ReturnEventPermanentToHand],
        },
        TriggeredAbility {
            condition: TriggerCondition::YOUR_CREATURES_COMBAT_DAMAGE_TO_PLAYER_ONCE,
            targets: TargetPlan::NONE,
            program: &[Instruction::draw(1)],
        },
    ],

    ..CardRules::EMPTY
};
