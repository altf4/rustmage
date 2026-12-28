const ZOMBIES: KeywordGrant = KeywordGrant {
    condition: None,
    requires_life_gain: false,
    filter: CreatureFilter {
        subtype: Some("Zombie"),
        tokens: Some(true),
        ..CreatureFilter::YOURS
    },
    source_only: false,
    own_turn: false,
    keywords: Keywords::HEXPROOF.union(Keywords::MENACE),
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::ensure_army(Card::from_catalogue_id(11159)),
            Instruction::amass(&["Zombie"], 1),
        ],
    }],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(ZOMBIES)],
    }],
    ..CardRules::EMPTY
};
