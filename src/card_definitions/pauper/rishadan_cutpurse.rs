pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility::enters(&[
        Instruction::MayPayCosts {
            payer: PlayerSet::Opponent,
            costs: &[ResolutionCost::mana(generic(1))],
            skip: 1,
        },
        Instruction::Skip(1),
        Instruction::sacrifice(PlayerSet::Opponent, SacrificeFilter::ANY, 1),
    ])],
    ..CardRules::EMPTY
};
