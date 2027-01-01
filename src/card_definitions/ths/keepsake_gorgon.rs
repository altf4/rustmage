pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 5),
    keywords: Keywords::DEATHTOUCH,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(5, &[ChoiceColor::Black; 2])),
        &[Instruction::Monstrosity(AmountValue::Fixed(1))],
    )],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfBecomesMonstrous,
        targets: one(TargetRule::Filtered {
            base: &TargetRule::OPPOSING_CREATURE,
            predicate: &TargetPredicate::WithoutSubtype("Gorgon"),
        }),
        program: &[Instruction::DESTROY],
    }],
    ..CardRules::EMPTY
};
