pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana_and_tap(ManaCost::with_symbols(
            0,
            &[ChoiceColor::Green, ChoiceColor::Blue],
        )),
        one(TargetRule::permanent(
            ARTIFACT_KIND | CREATURE_KIND | LAND_KIND,
            TargetRelation::Any,
        )),
        &[Instruction::DoubleCounters],
    )],
    ..CardRules::EMPTY
};
