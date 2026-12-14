const STRIKE: LiveStaticEffect = LiveStaticEffect {
    recipients: LiveStatRecipients::EnchantedOrEquippedCreaturesYouControl { tokens: None },
    condition: None,
    power: None,
    toughness: None,
    bonus_power: 0,
    bonus_toughness: 0,
    keywords: Keywords::DOUBLE_STRIKE,
    cannot_block_subtype: None,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::LiveKeywords(0, STRIKE)],
    }],
    extras: &CardExtras {
        live_static_effects: &[STRIKE],
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::BeginCombat,
            relation: CastRelation::Any,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::Filtered {
                base: &object(0),
                predicate: &TargetPredicate::AuraOrEquipmentAttachedToControlledCreature,
            }),
            TargetSpec::one(TargetRule::creature_you_control()),
        ]),
        program: &[Instruction::MayMoveAttachmentByGroups {
            attachment: 0,
            recipient: 1,
        }],
    }],
    ..CardRules::EMPTY
};
