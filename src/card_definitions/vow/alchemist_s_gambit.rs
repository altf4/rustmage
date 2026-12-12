pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ExtraTurnWithoutDamagePrevention {
                end_trigger: Some(0),
            },
            Instruction::ExileResolvingSpell,
        ],
    ),
    extras: &CardExtras {
        cleave: Some(&CleaveSpec {
            mana: ManaCost {
                generic: 4,
                colored: [0, 2, 0, 1, 0, 0],
            },
            x_symbols: 0,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::ExtraTurnWithoutDamagePrevention { end_trigger: None },
                Instruction::ExileResolvingSpell,
            ],
        }),
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Reflexive,
        targets: TargetPlan::NONE,
        program: &[Instruction::LoseGame(PlayerSet::Controller)],
    }],
    ..CardRules::EMPTY
};
