pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::Creature)),
    aura: Some(AuraSpec::CREATURE),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDies,
        targets: TargetPlan::NONE,
        program: &[Instruction::ReturnEventCardToHand],
    }],
    static_groups: &[
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Modify,
            fragments: &[StaticAbilityFragment::attachment_stats(2, 2)],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::CombatRestriction(
                0,
                CombatRestriction {
                    subject: Subject::Attached,
                    attack: false,
                    block: true,
                    unless: None,
                },
            )],
        },
    ],
    extras: &CardExtras {
        combat_restriction: Some(CombatRestriction {
            subject: Subject::Attached,
            attack: false,
            block: true,
            unless: None,
        }),
        ..CardExtras::EMPTY
    },

    ..CardRules::EMPTY
};
