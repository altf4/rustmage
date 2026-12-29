pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility::on_departure(
        DepartureRule::YOUR_OTHER_CREATURE_DIES.nontoken(),
        &[Instruction::draw(1), Instruction::lose_life(1)],
    )],
    keywords: Keywords::FLASH.union(Keywords::MENACE),
    ..CardRules::EMPTY
};
