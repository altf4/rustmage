const COMBAT: CombatRestriction = CombatRestriction {
    subject: Subject::Source,
    attack: true,
    block: false,
    unless: Some(StepGuard::at_least(StatValue::GRAVEYARD_CARDS, 5)),
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CombatRestriction(COMBAT)],
    }],
    activated: &[ActivatedAbility::cycling(ManaCost::with_symbols(
        0,
        &[ChoiceColor::Blue],
    ))],
    ..CardRules::EMPTY
};
