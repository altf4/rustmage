pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::YOUR_CREATURE),
        &[Instruction::GrantUntilEndTurn { ability: 0 }],
    ),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Granted(&TriggerCondition::SelfDies),
        &[Instruction::ReturnGrantedSource {
            counter: None,
            role: Some(Card(5248)),
        }],
    )],
    ..CardRules::EMPTY
};
