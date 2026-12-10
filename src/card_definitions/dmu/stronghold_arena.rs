pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::GainLifeScaled(
                PlayerSet::Controller,
                AmountValue::Multiple {
                    value: &AmountValue::KickerCount,
                    factor: 3,
                },
            )],
        },
        TriggeredAbility {
            condition: TriggerCondition::ControlledCreatureCombatDamagePlayerCohort,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::MayIfLibraryNotEmpty { skip: 1 },
                Instruction::RevealTopToHandLoseManaValue,
            ],
        },
    ],
    extras: &CardExtras {
        independent_kicker_costs: Some([
            ManaCost {
                colored: [0, 0, 0, 0, 1, 0],
                generic: 0,
            },
            ManaCost {
                colored: [1, 0, 0, 0, 0, 0],
                generic: 0,
            },
        ]),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
