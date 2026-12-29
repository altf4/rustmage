pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    static_groups: &[
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::ATTACHED_CANT_ATTACK],
        },
        StaticAbilityGroup {
            line: 2,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::CombatRestriction(
                CombatRestriction {
                    subject: Subject::Attached,
                    attack: false,
                    block: true,
                    unless: Some(StepGuard::Expression {
                        value: StatValue::GRAVEYARD_CARDS,
                        minimum: None,
                        maximum: Some(6),
                    }),
                },
            )],
        },
    ],

    ..CardRules::EMPTY
};
