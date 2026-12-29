pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    keywords: Keywords::MUTATE,
    extras: &CardExtras {
        mutate: Some(&MutateSpec {
            costs: &[ManaCost::with_symbols(2, &[ChoiceColor::White])],
            from_graveyard: false,
        }),
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfMutates,
        &[Instruction::affect_group(
            BattlefieldGroup::YOUR_OTHER_CREATURES,
            BattlefieldGroupEffect::Modify {
                power: 1,
                toughness: 1,
                amount: AmountValue::SourceMutations,
                keywords: Keywords::NONE,
            },
        )],
    )],
    ..CardRules::EMPTY
};
