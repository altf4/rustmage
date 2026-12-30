pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::CREATURE,
            predicate: &TargetPredicate::Attacking,
        }),
        &[Instruction::EXILE],
    ),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfCycled,
        targets: TargetPlan::up_to(
            2,
            TargetRule::Filtered {
                base: &TargetRule::CREATURE,
                predicate: &TargetPredicate::Attacking,
            },
        ),
        program: &[Instruction::EXILE],
    }],
    activated: &[ActivatedAbility::cycling(ManaCost::with_symbols(
        5,
        &[ChoiceColor::White, ChoiceColor::Blue, ChoiceColor::Green],
    ))],
    ..CardRules::EMPTY
};
