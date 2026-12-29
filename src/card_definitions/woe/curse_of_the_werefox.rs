pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::YOUR_CREATURE),
        &[Instruction::CreateRoleReflexive {
            token: Card(5330),
            ability: 0,
        }],
    ),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Reflexive,
        targets: TargetPlan::up_to(1, TargetRule::OPPOSING_CREATURE),
        program: &[Instruction::ReflexiveFight],
    }],
    ..CardRules::EMPTY
};
