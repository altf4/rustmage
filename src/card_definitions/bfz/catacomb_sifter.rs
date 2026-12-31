pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[
        TriggeredAbility::enters(&[Instruction::create_tokens(Card(15990), 1)]),
        TriggeredAbility::on_departure(
            DepartureRule::YOUR_OTHER_CREATURE_DIES,
            &[Instruction::scry(1)],
        ),
    ],
    extras: &CardExtras {
        devoid: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
