const LIMIT: CombatRestriction = CombatRestriction {
    subject: Subject::Source,
    attack: false,
    block: true,
    unless: Some(StepGuard::ControlsPermanentSubtypeAny(&["Goblin", "Orc"])),
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::TRAMPLE,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CombatRestriction(0, LIMIT)],
    }],
    extras: &CardExtras {
        combat_restriction: Some(LIMIT),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
