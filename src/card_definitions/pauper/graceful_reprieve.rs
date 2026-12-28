pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[Instruction::TriggerWhenTargetDiesThisTurn(0)],
    ),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Reflexive,
        targets: TargetPlan::NONE,
        program: &[Instruction::ReturnEventCard(ReturnSpec::OWNER)],
    }],
    ..CardRules::EMPTY
};
