const BONUS: EquipmentSpec = EquipmentSpec {
    stats: Stats {
        power: 0,
        toughness: 0,
    },
    keywords: Keywords::NONE,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::Creature)),
    aura: Some(AuraSpec {
        kinds: 1,
        relation: -1,
        bonus: BONUS,
    }),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[
            StaticAbilityFragment::AttachmentConditionalBonus {
                condition: StatValue::AttachedPermanentHasSubtype("Human"),
                bonus: EquipmentSpec {
                    stats: Stats {
                        power: 2,
                        toughness: 2,
                    },
                    keywords: Keywords::NONE,
                },
            },
            StaticAbilityFragment::CombatRestriction(
                0,
                CombatRestriction {
                    subject: Subject::Attached,
                    attack: true,
                    block: true,
                    unless: Some(StepGuard::Expression {
                        value: StatValue::AttachedPermanentHasSubtype("Human"),
                        minimum: Some(1),
                        maximum: None,
                    }),
                },
            ),
        ],
    }],
    extras: &CardExtras {
        combat_restriction: Some(CombatRestriction {
            subject: Subject::Attached,
            attack: true,
            block: true,
            unless: Some(StepGuard::Expression {
                value: StatValue::AttachedPermanentHasSubtype("Human"),
                minimum: Some(1),
                maximum: None,
            }),
        }),
        ..CardExtras::EMPTY
    },

    ..CardRules::EMPTY
};
