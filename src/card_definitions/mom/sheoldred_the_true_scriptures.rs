pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    keywords: Keywords::MENACE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::sacrifice(
            PlayerSet::Opponent,
            SacrificeFilter {
                kinds: CREATURE_KIND | PLANESWALKER_KIND,
                tokens: Some(false),
                ..SacrificeFilter::ANY
            },
            1,
        )],
    }],
    activated: &[ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::at_least(
            StatValue::Count(CountFilter::graveyard(CastRelation::Opponent, 0)),
            8,
        ),
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        cost: ActivationCost {
            colored: [0, 0, 1, 0, 0, 0],
            generic: 4,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::ExileBattlefieldSourceReturn {
            transformed: true,
            under_owner: true,
        }],
        sorcery: true,
        once_per_turn: false,
    }],
    extras: &CardExtras {
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
