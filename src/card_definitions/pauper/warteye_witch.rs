pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility::on_departure(
        DepartureRule::SELF_OR_YOUR_CREATURE_DIES,
        &[Instruction::scry(1)],
    )],
    ..CardRules::EMPTY
};
