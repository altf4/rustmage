const DEVOTION: DynamicStats = DynamicStats {
    power: Some(StatExpr {
        value: StatValue::Devotion(ChoiceColor::Red),
        multiplier: 1,
        offset: 0,
    }),
    toughness: None,
};
const SATYRS: &[Instruction] = &[
    Instruction::IfAmountAtLeast {
        value: AmountValue::DeathEventPower,
        minimum: 4,
        skip: 2,
    },
    Instruction::create_tokens(Card::from_catalogue_id(10350), 2),
    Instruction::Skip(1),
    Instruction::create_tokens(Card::from_catalogue_id(10350), 1),
];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Cda,
        fragments: &[StaticAbilityFragment::DynamicStats(DEVOTION)],
    }],
    // The nontoken qualification belongs only to the other-creature branch.
    triggers: &[TriggeredAbility::on_departure(
        DepartureRule::SELF_OR_YOUR_CREATURE_DIES.nontoken(),
        SATYRS,
    )],
    ..CardRules::EMPTY
};
