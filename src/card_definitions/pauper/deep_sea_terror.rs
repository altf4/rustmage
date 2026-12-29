const LIMIT: CombatRestriction = CombatRestriction {
    subject: Subject::Source,
    attack: true,
    block: false,
    unless: Some(StepGuard::Expression {
        value: StatValue::GRAVEYARD_CARDS,
        minimum: Some(7),
        maximum: None,
    }),
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CombatRestriction(LIMIT)],
    }],
    ..CardRules::EMPTY
};
