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
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Black])),
        TargetPlan::up_to(2, TargetRule::graveyard(0, TargetRelation::Any)),
        &[
            Instruction::exile_counted(CREATURE_KIND),
            Instruction::GainLife(PlayerSet::Controller, AmountValue::MovedCount),
        ],
    )],
    ..CardRules::EMPTY
};
