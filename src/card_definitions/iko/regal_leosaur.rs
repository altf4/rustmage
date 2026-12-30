pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::MUTATE,
    extras: &CardExtras {
        mutate: Some(&MutateSpec {
            costs: &[
                ManaCost::with_symbols(1, &[ChoiceColor::Red; 2]),
                ManaCost::with_symbols(1, &[ChoiceColor::White, ChoiceColor::Red]),
                ManaCost::with_symbols(1, &[ChoiceColor::White; 2]),
            ],
            from_graveyard: false,
        }),
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfMutates,
        &[Instruction::grow_group(
            BattlefieldGroup::YOUR_OTHER_CREATURES,
            2,
            1,
        )],
    )],
    ..CardRules::EMPTY
};
