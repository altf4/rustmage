pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Blue])),
        one(TargetRule::CREATURE),
        &[
            Instruction::MayPayCosts {
                payer: PlayerSet::TargetController,
                costs: &[ResolutionCost::mana(generic(1))],
                skip: 1,
            },
            Instruction::Skip(1),
            Instruction::Tap(Subject::Targets),
        ],
    )],
    ..CardRules::EMPTY
};
