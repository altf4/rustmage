pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    activated: &[
        ActivatedAbility {
            cost: ActivationCost {
                tap: true,
                ..ActivationCost::ZERO
            },
            guard: ActivationGuard::Always,
            origin: ActivationOrigin::Battlefield,
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::damage(1)],
            sorcery: false,
            cycling: false,
            exhaust: false,
            once_per_turn: false,
        },
        ActivatedAbility {
            cost: ActivationCost {
                tap: true,
                ..ActivationCost::ZERO
            },
            guard: ActivationGuard::Always,
            origin: ActivationOrigin::Battlefield,
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::damage(2)],
            sorcery: false,
            cycling: false,
            exhaust: false,
            once_per_turn: false,
        },
    ],
    static_groups: &[
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::AttachmentActivation {
                ability: 0,
                tap_attachment: false,
            }],
        },
        StaticAbilityGroup {
            line: 2,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::AttachmentConditionalActivation {
                ability: 1,
                condition: StatValue::AttachedPermanentHasSubtype("Wizard"),
            }],
        },
    ],

    ..CardRules::EMPTY
};
