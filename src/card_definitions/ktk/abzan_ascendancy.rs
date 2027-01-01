pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::enters(&[Instruction::put_group_counters(
            BattlefieldGroup::YOUR_CREATURES,
            CounterKind::PlusOne,
            1,
        )]),
        TriggeredAbility::on_departure(
            DepartureRule::YOUR_CREATURE_DIES.nontoken(),
            &[Instruction::create_tokens(Card::from_catalogue_id(5342), 1)],
        ),
    ],
    ..CardRules::EMPTY
};
