pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::PLAYER),
        &[
            Instruction::DiscardRandom(PlayerSet::Targeted, 1),
            Instruction::MayPayCosts {
                payer: PlayerSet::Targeted,
                costs: &[ResolutionCost::mana(generic(1))],
                skip: 1,
            },
            Instruction::Skip(1),
            Instruction::DiscardRandom(PlayerSet::Targeted, 1),
        ],
    ),
    ..CardRules::EMPTY
};
