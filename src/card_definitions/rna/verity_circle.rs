pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::OpponentCreatureTappedOutsideDeclaration,
        &[Instruction::may(1), Instruction::draw(1)],
    )],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost::with_symbols(4, &[ChoiceColor::Blue])),
        one(TargetRule::Filtered {
            base: &TargetRule::CREATURE,
            predicate: &TargetPredicate::WithoutKeyword(Keywords::FLYING),
        }),
        &[Instruction::Tap(Subject::Targets)],
    )],
    ..CardRules::EMPTY
};
