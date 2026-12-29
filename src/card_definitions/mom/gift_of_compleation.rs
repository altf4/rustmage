pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::enters(&[Instruction::CreateTokensEnteringWithCounters {
            token: Card::from_catalogue_id(6068),
            amount: 1,
            kind: CounterKind::PlusOne,
            counters: AmountValue::Fixed(3),
        }]),
        TriggeredAbility::on_departure(
            DepartureRule {
                subtypes: &["Phyrexian"],
                ..DepartureRule::YOUR_PERMANENT_DIES
            },
            &[Instruction::surveil(1)],
        ),
    ],
    ..CardRules::EMPTY
};
