pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::Creature)),
    aura: Some(AuraSpec::CREATURE),
    static_groups: &[
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Type,
            fragments: &[StaticAbilityFragment::AttachedCharacteristics(
                &AttachedCharacteristics {
                    name: None,
                    form: PermanentForm::Preserve,
                    creature_types: &["Spirit"],
                    colors: &[],
                    base: None,
                },
            )],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::CombatRestriction(
                0,
                CombatRestriction {
                    subject: Subject::Attached,
                    attack: true,
                    block: true,
                    unless: None,
                },
            )],
        },
    ],
    extras: &CardExtras {
        combat_restriction: Some(CombatRestriction {
            subject: Subject::Attached,
            attack: true,
            block: true,
            unless: None,
        }),
        ..CardExtras::EMPTY
    },

    ..CardRules::EMPTY
};
