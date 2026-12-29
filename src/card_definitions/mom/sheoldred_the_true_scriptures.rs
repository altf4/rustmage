pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    keywords: Keywords::MENACE,
    triggers: &[TriggeredAbility::enters(&[Instruction::sacrifice(
        PlayerSet::Opponent,
        SacrificeFilter {
            kinds: CREATURE_KIND | PLANESWALKER_KIND,
            tokens: Some(false),
            ..SacrificeFilter::ANY
        },
        1,
    )])],
    activated: &[ActivatedAbility {
        guard: ActivationGuard::at_least(
            StatValue::Count(CountFilter::graveyard(CastRelation::Opponent, 0)),
            8,
        ),
        sorcery: true,
        ..ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(4, &[ChoiceColor::Black])),
            &[Instruction::ExileBattlefieldSourceReturn {
                transformed: true,
                under_owner: true,
            }],
        )
    }],
    extras: &CardExtras {
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
