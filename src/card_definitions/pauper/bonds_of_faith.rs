pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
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
            StaticAbilityFragment::CombatRestriction(CombatRestriction {
                subject: Subject::Attached,
                attack: true,
                block: true,
                unless: Some(StepGuard::at_least(
                    StatValue::AttachedPermanentHasSubtype("Human"),
                    1,
                )),
            }),
        ],
    }],

    ..CardRules::EMPTY
};
