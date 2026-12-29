pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::Filtered {
        base: &TargetRule::CREATURE,
        predicate: &TargetPredicate::Colors(17),
    })),
    aura: Some(AuraSpec::CREATURE),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Granted(&TriggerCondition::AtStep {
            step: TriggerStep::Upkeep,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        }),
        targets: TargetPlan::NONE,
        program: &[
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::Discard,
                players: PlayerSet::Controller,
                filter: SacrificeFilter::ANY,
                amount: AmountValue::Fixed(1),
                optional_skip: Some(1),
            },
            Instruction::Skip(1),
            Instruction::SacrificeSource,
        ],
    }],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::AttachmentTrigger(0)],
    }],
    extras: &CardExtras {
        enchant_restriction: Some(EnchantRestriction::Colors(17)),
        ..CardExtras::EMPTY
    },

    ..CardRules::EMPTY
};
