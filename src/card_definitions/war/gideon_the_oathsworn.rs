pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 4,
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::attack_with(2, AttackerFilter::ExceptPlaneswalkerSubtype("Gideon")),
        &[Instruction::PutCountersOnDeclaredAttackers {
            kind: CounterKind::PlusOne,
            amount: 1,
        }],
    )],
    activated: &[
        ActivatedAbility::loyalty(
            2,
            TargetPlan::NONE,
            &[
                Instruction::ChangeForm {
                    subject: Subject::Source,
                    mode: AnimationTypeMode::AddCreature,
                    spec: &AnimationSpec {
                        creature_types: AnimationCreatureTypes::Named(&["Soldier"]),
                        base: Some((5, 5)),
                        ..AnimationSpec::UNTIL_END_OF_TURN
                    },
                    colors: Some(colors::WHITE),
                    base_size: None,
                },
                Instruction::PreventDamageToSourceThisTurn,
            ],
        ),
        ActivatedAbility::loyalty(
            -9,
            TargetPlan::NONE,
            &[Instruction::ExileSourceAndBattlefieldGroup(&[
                BattlefieldFilter::OPPOSING_CREATURE,
            ])],
        ),
    ],
    ..CardRules::EMPTY
};
