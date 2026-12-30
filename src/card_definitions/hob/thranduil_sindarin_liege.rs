pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::LANDFALL,
        &[Instruction::create_tokens(Card(5297), 1)],
    )],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::CreatureGroupBonus {
            filters: &[CreatureFilter::OTHER_YOURS.with_subtype("Elf")],
            stats: Stats {
                power: 1,
                toughness: 1,
            },
        }],
    }],
    extras: &CardExtras {
        adventure_identity: Some("Thranduil, Sindarin Liege // Silvan Rally"),
        adventure_spell: Some(Card(5218)),
        cost_alternatives: &[
            ManaCost::with_symbols(2, &[ChoiceColor::Blue, ChoiceColor::Green]),
            ManaCost::with_symbols(2, &[ChoiceColor::Blue; 2]),
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
