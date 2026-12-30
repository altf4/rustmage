pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    triggers: &[
        TriggeredAbility::enters(&[Instruction::affect_group(
            BattlefieldGroup::CREATURES,
            BattlefieldGroupEffect::Modify {
                power: -1,
                toughness: -1,
                amount: AmountValue::ChosenX,
                keywords: Keywords::NONE,
            },
        )]),
        TriggeredAbility::on_departure(
            DepartureRule::YOUR_CREATURE_DIES,
            &[Instruction::LoseLife(
                PlayerSet::Opponent,
                AmountValue::Fixed(1),
            )],
        ),
        TriggeredAbility::on_departure(
            DepartureRule::OPPOSING_CREATURE_DIES,
            &[Instruction::gain_life(1)],
        ),
    ],
    ..CardRules::EMPTY
};
