pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    keywords: Keywords::FLYING,
    triggers: &[
        TriggeredAbility::ward::<2>(),
        TriggeredAbility::enters(&[Instruction::CreatureStatsUntilNextTurn {
            filter: CreatureFilter::OPPONENTS,
            power: -3,
            toughness: 0,
        }]),
    ],
    ..CardRules::EMPTY
};
