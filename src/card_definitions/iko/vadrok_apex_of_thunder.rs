pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::MUTATE
        .union(Keywords::FLYING)
        .union(Keywords::FIRST_STRIKE),
    extras: &CardExtras {
        mutate: Some(&MutateSpec {
            costs: &[
                ManaCost::with_symbols(
                    1,
                    &[ChoiceColor::White, ChoiceColor::Red, ChoiceColor::Red],
                ),
                ManaCost::with_symbols(1, &[ChoiceColor::Blue, ChoiceColor::Red, ChoiceColor::Red]),
            ],
            from_graveyard: false,
        }),
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfMutates,
        targets: one(TargetRule::Filtered {
            base: &TargetRule::Object(ObjectTarget {
                max_mana: 3,
                ..ObjectTarget::YOUR_GRAVEYARD
            }),
            predicate: &TargetPredicate::WithoutKinds(CREATURE_KIND),
        }),
        program: &[Instruction::CastTargetedGraveyardFreeWithoutExile],
    }],
    ..CardRules::EMPTY
};
