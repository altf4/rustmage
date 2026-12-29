pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[Instruction::GrantUntilEndTurn { ability: 0 }],
    ),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Granted(&TriggerCondition::SelfDies),
        &[Instruction::ReturnGrantedSource {
            counter: Some((CounterKind::PlusOne, 1)),
            role: None,
        }],
    )],

    ..CardRules::EMPTY
};
