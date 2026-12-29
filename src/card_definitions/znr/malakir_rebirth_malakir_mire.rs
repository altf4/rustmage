pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::lose_life(2),
            Instruction::GrantTargetTriggerUntilEndOfTurn(0),
        ],
    ),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Granted(&TriggerCondition::SelfDies),
        &[Instruction::ReturnGrantedSource {
            counter: None,
            role: None,
        }],
    )],
    ..CardRules::EMPTY
};
