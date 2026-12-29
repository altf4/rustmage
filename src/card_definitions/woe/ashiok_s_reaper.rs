pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::on_departure(
        DepartureRule {
            kinds: ENCHANTMENT_KIND,
            ..DepartureRule::YOUR_PERMANENT_DIES
        },
        &[Instruction::draw(1)],
    )],
    ..CardRules::EMPTY
};
