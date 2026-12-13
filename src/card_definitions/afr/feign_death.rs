pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[Instruction::GrantUntilEndTurn { ability: 0 }],
    ),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Granted(&TriggerCondition::SelfDies),
        targets: TargetPlan::NONE,
        program: &[Instruction::ReturnGrantedSource {
            counter: Some((CounterKind::PlusOne, 1)),
            role: None,
        }],
    }],

    ..CardRules::EMPTY
};
