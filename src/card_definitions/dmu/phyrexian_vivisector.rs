pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::on_departure(
        DepartureRule::YOUR_CREATURE_DIES,
        &[Instruction::scry(1)],
    )],
    ..CardRules::EMPTY
};
