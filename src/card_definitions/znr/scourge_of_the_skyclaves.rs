const SIZE: StatExpr = StatExpr {
    value: StatValue::HighestLifeTotal,
    multiplier: -1,
    offset: 20,
};
const STATS: DynamicStats = DynamicStats {
    power: Some(SIZE),
    toughness: Some(SIZE),
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Cda,
        fragments: &[StaticAbilityFragment::DynamicStats(STATS)],
    }],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfCastKicked,
        &[Instruction::LoseLifeFraction {
            players: PlayerSet::Each,
            fraction: LifeFraction::HalfRoundedUp,
        }],
    )],
    extras: &CardExtras {
        kicker_cost: Some(ManaCost::with_symbols(4, &[ChoiceColor::Black])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
