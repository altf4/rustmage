pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::grow(Subject::Targets, 2, 0),
            Instruction::GrantUntilEndTurn { ability: 0 },
        ],
    ),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Granted(&TriggerCondition::SelfDies),
        &[
            Instruction::ReturnGrantedSource {
                counter: None,
                role: None,
            },
            Instruction::create_tokens(Card(5302), 1),
        ],
    )],
    ..CardRules::EMPTY
};
