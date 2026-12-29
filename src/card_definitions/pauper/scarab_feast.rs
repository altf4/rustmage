pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(
            3,
            TargetRule::Grouped {
                base: &TargetRule::graveyard(0, TargetRelation::Any),
                constraint: TargetGroupConstraint::SameGraveyard,
            },
        ),
        &[Instruction::EXILE],
    ),
    activated: &[ActivatedAbility::cycling(ManaCost::with_symbols(
        0,
        &[ChoiceColor::Black],
    ))],
    ..CardRules::EMPTY
};
