pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    triggers: &[TriggeredAbility::on_departure(
        DepartureRule {
            subtypes: &["Elf", "Berserker"],
            nontoken: true,
            ..DepartureRule::YOUR_OTHER_PERMANENT_DIES
        },
        &[Instruction::draw(1), Instruction::lose_life(1)],
    )],
    ..CardRules::EMPTY
};
