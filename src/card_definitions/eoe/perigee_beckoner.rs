pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: one(TargetRule::OTHER_CREATURE_YOU_CONTROL),
            program: &[
                Instruction::grow(Subject::Targets, 2, 0),
                Instruction::GrantUntilEndTurn { ability: 1 },
            ],
        },
        TriggeredAbility::untargeted(
            TriggerCondition::Granted(&TriggerCondition::SelfDies),
            &[Instruction::ReturnGrantedSource {
                counter: None,
                role: None,
            }],
        ),
    ],
    extras: &CardExtras {
        warp_cost: Some(ManaCost::with_symbols(1, &[ChoiceColor::Black])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
