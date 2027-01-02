pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    keywords: Keywords::REACH,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::Green; 3])),
        &[Instruction::Monstrosity(AmountValue::Fixed(3))],
    )],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfBecomesMonstrous,
        targets: one(TargetRule::Filtered {
            base: &TargetRule::OPPOSING_CREATURE,
            predicate: &TargetPredicate::Keyword(Keywords::FLYING),
        }),
        program: &[Instruction::DESTROY],
    }],
    ..CardRules::EMPTY
};
