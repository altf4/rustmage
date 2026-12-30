const CREATURE: SacrificeFilter = SacrificeFilter::CREATURE;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: Keywords::FLYING.union(Keywords::TRAMPLE),
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost::sacrifice(CREATURE)),
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility::enters(&[Instruction::sacrifice(
        PlayerSet::Opponent,
        CREATURE,
        1,
    )])],
    ..CardRules::EMPTY
};
