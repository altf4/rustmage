pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEntersIfCastByController,
        targets: one(TargetRule::in_your_graveyard(CREATURE_KIND)),
        program: &[
            Instruction::IfTargetManaValueAtMostAmount {
                maximum: AmountValue::Stat(StatValue::ControllerDomain),
                skip: 2,
            },
            Instruction::return_targets(ReturnSpec::OWNER),
            Instruction::Skip(1),
            Instruction::RETURN_TO_HAND,
        ],
    }],
    ..CardRules::EMPTY
};
