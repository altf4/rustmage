pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::SacrificeSourceUnlessEscaped],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfEntersOrAttacks,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::DiscardRememberKinds(PlayerSet::Opponent, 1),
                Instruction::UnlessDiscardedNonland { skip: 1 },
                Instruction::LoseLife(PlayerSet::Opponent, AmountValue::Fixed(3)),
            ],
        },
    ],
    extras: &CardExtras {
        escape_cost: Some((
            ManaCost {
                generic: 0,
                colored: [0, 0, 2, 2, 0, 0],
            },
            5,
        )),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
