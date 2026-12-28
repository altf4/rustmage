pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::Creature)),
    aura: Some(AuraSpec::CREATURE),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 2)],
    }],
    static_groups: &[StaticAbilityGroup {
        line: 2,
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
    }],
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
