pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::affect_group(
            BattlefieldGroup::YOUR_CREATURES,
            BattlefieldGroupEffect::grant_trigger(0),
        )],
    ),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Granted(&TriggerCondition::SelfDies),
        targets: one(TargetRule::OPPOSING_CREATURE),
        program: &[Instruction::damage(2)],
    }],
    ..CardRules::EMPTY
};
