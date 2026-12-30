pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    triggers: &[TriggeredAbility::on_departure(
        DepartureRule {
            kinds: CREATURE_KIND | PLANESWALKER_KIND,
            subject: DepartureSubject::SelfOrOtherMatching,
            ..DepartureRule::YOUR_PERMANENT_DIES
        },
        &[Instruction::lose_and_gain_life(1)],
    )],
    ..CardRules::EMPTY
};
