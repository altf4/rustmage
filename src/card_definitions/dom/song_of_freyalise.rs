pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 1 },
            targets: TargetPlan::NONE,
            program: &[Instruction::GrantControlledCreatureActivationUntilNextTurn(
                0,
            )],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 2 },
            targets: TargetPlan::NONE,
            program: &[Instruction::GrantControlledCreatureActivationUntilNextTurn(
                0,
            )],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 3 },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::affect_group(
                    BattlefieldGroup::YOUR_CREATURES,
                    BattlefieldGroupEffect::AddCounters {
                        kind: CounterKind::PlusOne,
                        amount: AmountValue::Fixed(1),
                        remember: true,
                    },
                ),
                Instruction::GrantRememberedCreatures(
                    Keywords::VIGILANCE
                        .union(Keywords::TRAMPLE)
                        .union(Keywords::INDESTRUCTIBLE),
                ),
            ],
        },
    ],
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            tap: true,

            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::AddMana(ManaProduction::any_color(1))],
        sorcery: false,
        once_per_turn: false,
        cycling: false,
        exhaust: false,
    }],
    extras: &CardExtras {
        self_granted_activation_templates: &[0],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
