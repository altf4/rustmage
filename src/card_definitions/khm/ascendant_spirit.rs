pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    extras: &CardExtras {
        snow: true,
        activation_snow_costs: &[(0, 2), (1, 3), (2, 4)],
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::ZERO),
            &[
                Instruction::SetCreatureTypes {
                    subject: Subject::Source,
                    types: &["Spirit", "Warrior"],
                },
                Instruction::SetBaseStatsPermanent {
                    subject: Subject::Source,
                    power: Some(2),
                    toughness: Some(3),
                },
            ],
        ),
        ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::ZERO),
            &[
                Instruction::IfSourceCreatureSubtype {
                    subtype: "Warrior",
                    skip: 3,
                },
                Instruction::put_counters(Subject::Source, CounterKind::Flying, 1),
                Instruction::SetCreatureTypes {
                    subject: Subject::Source,
                    types: &["Spirit", "Warrior", "Angel"],
                },
                Instruction::SetBaseStatsPermanent {
                    subject: Subject::Source,
                    power: Some(4),
                    toughness: Some(4),
                },
            ],
        ),
        ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::ZERO),
            &[
                Instruction::IfSourceCreatureSubtype {
                    subtype: "Angel",
                    skip: 2,
                },
                Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 2),
                Instruction::GrantSourcePermanentTrigger(0),
            ],
        ),
    ],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Granted(&TriggerCondition::COMBAT_DAMAGE_TO_PLAYER),
        &[Instruction::draw(1)],
    )],
    ..CardRules::EMPTY
};
