const CREATE_ARMY: Instruction = Instruction::EnsureArmy {
    player: PlayerSet::Controller,
    token: Card::from_catalogue_id(11159),
};

const fn amass(amount: AmountValue) -> Instruction {
    Instruction::Amass {
        player: PlayerSet::Controller,
        amount,
        subtype: &["Zombie"],
        remember: false,
    }
}

const ZOMBIE_TOKEN_FLIGHT: KeywordGrant = KeywordGrant {
    filter: CreatureFilter {
        relation: 0,
        other: false,
        subtype: Some("Zombie"),
        keyword: Keywords::NONE,
        attacking: false,
        tokens: Some(true),
        artifact: false,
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
        program: &[CREATE_ARMY, amass(AmountValue::Fixed(2))],
    }],
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(0, ZOMBIE_TOKEN_FLIGHT)],
    }],
    extras: &CardExtras {
        keyword_grants: &[ZOMBIE_TOKEN_FLIGHT],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
