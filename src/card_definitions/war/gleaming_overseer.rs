const ZOMBIES: KeywordGrant = KeywordGrant {
    condition: None,
    requires_life_gain: false,
    filter: CreatureFilter {
        relation: 0,
        other: false,
        subtype: Some("Zombie"),
        keyword: Keywords::NONE,
        attacking: false,
        tokens: Some(true),
        artifact: false,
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
            Instruction::EnsureArmy {
                player: PlayerSet::Controller,
                token: Card::from_catalogue_id(11159),
            },
            Instruction::Amass {
                player: PlayerSet::Controller,
                amount: AmountValue::Fixed(1),
                subtype: &["Zombie"],
                remember: false,
            },
        ],
    }],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(0, ZOMBIES)],
    }],
    extras: &CardExtras {
        keyword_grants: &[ZOMBIES],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
