pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    triggers: &[TriggeredAbility::on_departure(
        DepartureRule {
            minimum_power: Some(4),
            ..DepartureRule::SELF_OR_YOUR_CREATURE_DIES
        },
        &[
            Instruction::ensure_army(Card(15270)),
            Instruction::amass(&["Orc"], 2),
        ],
    )],
    ..CardRules::EMPTY
};
