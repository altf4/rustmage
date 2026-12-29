const LOYALTY: ActivatedAbility = ActivatedAbility {
    sorcery: true,
    ..ActivatedAbility::untargeted(ActivationCost::ZERO, &[])
};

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
        ActivatedAbility {
            cost: ActivationCost::loyalty(2),
            program: &[
                Instruction::ChangeForm {
                    subject: Subject::Source,
                    mode: AnimationTypeMode::AddCreature,
                    spec: &AnimationSpec {
                        artifact: false,
                        creature_types: AnimationCreatureTypes::Named(&["Soldier"]),
                        base: Some((5, 5)),
                        keywords: Keywords::NONE,
                        duration: AnimationDuration::EndOfTurn,
                    },
                    colors: Some(colors::WHITE),
                    base_size: None,
                },
                Instruction::PreventDamageToSourceThisTurn,
            ],
            ..LOYALTY
        },
        ActivatedAbility {
            cost: ActivationCost::loyalty(-9),
            program: &[Instruction::ExileSourceAndBattlefieldGroup(&[
                BattlefieldFilter::OPPOSING_CREATURE,
            ])],
            ..LOYALTY
        },
    ],
    ..CardRules::EMPTY
};
