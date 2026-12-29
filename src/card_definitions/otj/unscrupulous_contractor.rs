pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[
        TriggeredAbility::enters(&[
            Instruction::may_sacrifice(SacrificeFilter::CREATURE, 1),
            Instruction::Reflexive { ability: 1 },
        ]),
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: one(TargetRule::PLAYER),
            program: &[
                Instruction::Draw(PlayerSet::Targeted, AmountValue::Fixed(2)),
                Instruction::LoseLife(PlayerSet::Targeted, AmountValue::Fixed(2)),
            ],
        },
    ],
    extras: &CardExtras {
        plot_cost: Some(ManaCost::with_symbols(2, &[ChoiceColor::Black])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
