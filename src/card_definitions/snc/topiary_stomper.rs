const RESTRICTION: CombatRestriction = CombatRestriction {
    subject: Subject::Source,
    attack: true,
    block: true,
    unless: Some(StepGuard::at_least(StatValue::CONTROLLER_LANDS, 7)),
};
const STATIC: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 2,
    first_layer: AbilityLayer::Rule,
    fragments: &[StaticAbilityFragment::CombatRestriction(RESTRICTION)],
}];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::VIGILANCE,
    triggers: &[TriggeredAbility::enters(&[Instruction::search(
        SearchSpec::to_battlefield(SearchFilter::BasicLand, 1, true),
    )])],
    static_groups: STATIC,
    ..CardRules::EMPTY
};
