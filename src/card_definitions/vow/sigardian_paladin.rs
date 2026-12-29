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
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            generic: 1,
            colored: [1, 0, 0, 0, 1, 0],
            mana_component: true,
            ..ActivationCost::ZERO
        },
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        once_per_turn: false,
        sorcery: false,
        exhaust: false,
        cycling: false,
        targets: one(TargetRule::Filtered {
            base: &TargetRule::YOUR_CREATURE,
            predicate: &TargetPredicate::HasCounter(CounterKind::PlusOne),
        }),
        program: &[Instruction::GrantKeywords {
            subject: Subject::Targets,
            keywords: Keywords::TRAMPLE.union(Keywords::LIFELINK),
        }],
    }],
    ..CardRules::EMPTY
};
