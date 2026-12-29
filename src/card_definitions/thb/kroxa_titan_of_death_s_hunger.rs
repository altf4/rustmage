pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    triggers: &[
        TriggeredAbility::enters(&[Instruction::SacrificeSourceUnlessEscaped]),
        TriggeredAbility::untargeted(
            TriggerCondition::SelfEntersOrAttacks,
            &[
                Instruction::DiscardRememberKinds(PlayerSet::Opponent, 1),
                Instruction::UnlessDiscardedNonland { skip: 1 },
                Instruction::LoseLife(PlayerSet::Opponent, AmountValue::Fixed(3)),
            ],
        ),
    ],
    extras: &CardExtras {
        escape_cost: Some((
            ManaCost::with_symbols(
                0,
                &[
                    ChoiceColor::Black,
                    ChoiceColor::Black,
                    ChoiceColor::Red,
                    ChoiceColor::Red,
                ],
            ),
            5,
        )),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
