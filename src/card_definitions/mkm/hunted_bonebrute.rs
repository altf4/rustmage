pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 2),
    keywords: Keywords::MENACE,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: one(TargetRule::OPPONENT),
            program: &[Instruction::CreateTokens {
                players: PlayerSet::Targeted,
                token: Card(5256),
                amount: AmountValue::Fixed(2),
                tapped: false,
            }],
        },
        TriggeredAbility::dies(&[Instruction::LoseLife(
            PlayerSet::Opponent,
            AmountValue::Fixed(3),
        )]),
    ],
    extras: &CardExtras {
        disguise_cost: Some(ManaCost::with_symbols(1, &[ChoiceColor::Black])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
