pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    activated: &[ActivatedAbility::tap(&[Instruction::AddMana(
        ManaProduction::Choice {
            mask: colors::BLACK | colors::GREEN,
            amount: 1,
        },
    )])],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(
            KeywordGrant::source(Keywords::DEATHTOUCH).when(StatValue::AtLeast {
                value: &StatValue::CONTROLLER_GRAVEYARD_CARD_TYPES,
                minimum: 4,
            }),
        )],
    }],
    ..CardRules::EMPTY
};
