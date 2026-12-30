pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana_and_tap(ManaCost::with_symbols(1, &[ChoiceColor::Black])),
        TargetPlan::exactly(2, TargetRule::graveyard(0, TargetRelation::Opponent)),
        &[Instruction::EXILE, Instruction::Explore(Subject::Source)],
    )],
    ..CardRules::EMPTY
};
