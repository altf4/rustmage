pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(
            KeywordGrant::source(Keywords::TRAMPLE.union(Keywords::LIFELINK))
                .when(StatValue::PlacedPlusOneOnCreatureThisTurn),
        )],
    }],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost::with_symbols(
            1,
            &[ChoiceColor::White, ChoiceColor::Green],
        )),
        one(TargetRule::Filtered {
            base: &TargetRule::YOUR_CREATURE,
            predicate: &TargetPredicate::HasCounter(CounterKind::PlusOne),
        }),
        &[Instruction::GrantKeywords {
            subject: Subject::Targets,
            keywords: Keywords::TRAMPLE.union(Keywords::LIFELINK),
        }],
    )],
    ..CardRules::EMPTY
};
