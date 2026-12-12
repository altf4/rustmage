const TOKENS: LiveStaticEffect = LiveStaticEffect {
    recipients: LiveStatRecipients::ControlledCreatureTokens,
    condition: None,
    power: Some(LiveStatValue::Fixed(3)),
    toughness: Some(LiveStatValue::Fixed(3)),
    bonus_power: 0,
    bonus_toughness: 0,
    keywords: Keywords::NONE,
    cannot_block_subtype: None,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::RemoveLiveAbilities(TOKENS),
            StaticAbilityFragment::LiveBase(0, TOKENS),
        ],
    }],
    extras: &CardExtras {
        live_static_effects: &[TOKENS],
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::Upkeep,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::May { skip: 1 }, Instruction::TransformSource],
    }],
    ..CardRules::EMPTY
};
