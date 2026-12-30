pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::on_departure(
        DepartureRule {
            kinds: ENCHANTMENT_KIND,
            ..DepartureRule::YOUR_PERMANENT_DIES
        },
        &[Instruction::LoseLife(
            PlayerSet::Opponent,
            AmountValue::Fixed(1),
        )],
    )],
    ..CardRules::EMPTY
};
