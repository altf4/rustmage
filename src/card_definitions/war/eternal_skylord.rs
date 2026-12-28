const ZOMBIE_TOKEN_FLIGHT: KeywordGrant = KeywordGrant {
    filter: CreatureFilter {
        subtype: Some("Zombie"),
        tokens: Some(true),
        ..CreatureFilter::YOURS
    },
    condition: None,
    requires_life_gain: false,
    source_only: false,
    own_turn: false,
    keywords: Keywords::FLYING,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::ensure_army(Card::from_catalogue_id(11159)),
            Instruction::amass(&["Zombie"], 2),
        ],
    }],
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(ZOMBIE_TOKEN_FLIGHT)],
    }],
    ..CardRules::EMPTY
};
