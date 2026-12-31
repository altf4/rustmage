pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Any),
        &[
            Instruction::damage(3),
            Instruction::MayPayCosts {
                payer: PlayerSet::TargetOrController,
                costs: &[ResolutionCost::mana(ManaCost::with_symbols(
                    0,
                    &[ChoiceColor::Red, ChoiceColor::Red],
                ))],
                skip: 2,
            },
            Instruction::may_for(PlayerSet::TargetOrController, 1),
            Instruction::CopyResolvingSpell(PlayerSet::TargetOrController),
        ],
    ),
    ..CardRules::EMPTY
};
