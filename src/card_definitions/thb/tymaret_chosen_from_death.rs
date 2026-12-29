const DEVOTION: DynamicStats = DynamicStats {
    power: None,
    toughness: Some(StatExpr {
        value: StatValue::Devotion(ChoiceColor::Black),
        multiplier: 1,
        offset: 0,
    }),
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 0),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Cda,
        fragments: &[StaticAbilityFragment::DynamicStats(DEVOTION)],
    }],
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            generic: 1,
            colored: [0, 0, 1, 0, 0, 0],
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::up_to(2, TargetRule::graveyard(0, TargetRelation::Any)),
        program: &[
            Instruction::exile_counted(CREATURE_KIND),
            Instruction::GainLife(PlayerSet::Controller, AmountValue::MovedCount),
        ],
        sorcery: false,
        once_per_turn: false,
        exhaust: false,
        cycling: false,
    }],
    ..CardRules::EMPTY
};
