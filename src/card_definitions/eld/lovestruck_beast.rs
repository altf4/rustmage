const RESTRICTION: CombatRestriction = CombatRestriction {
    subject: Subject::Source,
    attack: true,
    block: false,
    unless: Some(StepGuard::ControlsCreatureWithStats {
        power: 1,
        toughness: 1,
    }),
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CombatRestriction(0, RESTRICTION)],
    }],
    extras: &CardExtras {
        combat_restriction: Some(RESTRICTION),
        adventure_identity: Some("Lovestruck Beast // Heart's Desire"),
        adventure_spell: Some(Card::from_catalogue_id(10531)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
