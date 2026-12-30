const BASE: LiveStaticEffect = LiveStaticEffect {
    recipients: LiveStatRecipients::Creatures {
        relation: CastRelation::You,
        other: true,
        enchanted_by_controller: false,
    },
    condition: None,
    power: Some(LiveStatValue::Fixed(5)),
    toughness: Some(LiveStatValue::Fixed(3)),
    bonus_power: 0,
    bonus_toughness: 0,
    keywords: Keywords::NONE,
    cannot_block_subtype: None,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(7, 5),
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::ControlledSubtypeAttacksEachCombat(
                "Juggernaut",
            )],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Rule,
            fragments: &[
                StaticAbilityFragment::ControlledSubtypeCannotBeBlockedBySubtype {
                    attacker: "Juggernaut",
                    blocker: "Wall",
                },
            ],
        },
        StaticAbilityGroup {
            line: 2,
            first_layer: AbilityLayer::Type,
            fragments: &[
                StaticAbilityFragment::ControlledCreatureSubtype {
                    grant: CreatureSubtypeGrant::OtherNamed("Juggernaut"),
                    required_subtype: None,
                },
                StaticAbilityFragment::LiveBase(0, BASE),
            ],
        },
    ],
    extras: &CardExtras {
        live_static_effects: &[BASE],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
