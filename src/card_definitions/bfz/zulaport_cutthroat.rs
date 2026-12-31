pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility::on_departure(
        DepartureRule::SELF_OR_YOUR_CREATURE_DIES,
        &[Instruction::lose_and_gain_life(1)],
    )],
    ..CardRules::EMPTY
};
