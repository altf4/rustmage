pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    keywords: Keywords::FLASH,
    triggers: &[TriggeredAbility::on_departure(
        DepartureRule::YOUR_CREATURE_DIES,
        &[Instruction::sacrifice(
            PlayerSet::Opponent,
            SacrificeFilter::CREATURE,
            1,
        )],
    )],
    ..CardRules::EMPTY
};
