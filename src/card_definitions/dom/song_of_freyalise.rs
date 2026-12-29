pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 1 },
            &[Instruction::GrantControlledCreatureActivationUntilNextTurn(
                0,
            )],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 2 },
            &[Instruction::GrantControlledCreatureActivationUntilNextTurn(
                0,
            )],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 3 },
            &[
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
        ),
    ],
    activated: &[ActivatedAbility::TAP_ANY_COLOR],
    extras: &CardExtras {
        self_granted_activation_templates: &[0],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
