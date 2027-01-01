pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    keywords: Keywords::FIRST_STRIKE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: one(TargetRule::Filtered {
            base: &TargetRule::in_your_graveyard(CREATURE_KIND),
            predicate: &TargetPredicate::PowerAtMost(2),
        }),
        program: &[
            Instruction::MayPayManaAlternatives {
                costs: &[
                    ManaCost::with_symbols(0, &[ChoiceColor::White; 2]),
                    ManaCost::with_symbols(0, &[ChoiceColor::White, ChoiceColor::Black]),
                    ManaCost::with_symbols(0, &[ChoiceColor::Black; 2]),
                ],
                skip: 1,
            },
            Instruction::ReturnTargetTappedAttacking,
        ],
    }],
    ..CardRules::EMPTY
};
