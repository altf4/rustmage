pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Black])),
        one(TargetRule::your_permanent(
            CREATURE_KIND | LAND_KIND | ARTIFACT_KIND,
        )),
        &[Instruction::DESTROY],
    )],
    ..CardRules::EMPTY
};
