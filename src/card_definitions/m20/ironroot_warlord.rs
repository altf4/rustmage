const CREATURE_POWER: DynamicStats = DynamicStats {
    power: Some(StatExpr {
        value: StatValue::Count(CountFilter::controlled(CREATURE_KIND)),
        multiplier: 1,
        offset: 0,
    }),
    toughness: None,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 5),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Cda,
        fragments: &[StaticAbilityFragment::DynamicStats(CREATURE_POWER)],
    }],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(
            3,
            &[ChoiceColor::White, ChoiceColor::Green],
        )),
        &[Instruction::create_tokens(Card::from_catalogue_id(5318), 1)],
    )],
    ..CardRules::EMPTY
};
