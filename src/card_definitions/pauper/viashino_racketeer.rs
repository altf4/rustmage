const DISCARD: ResolutionCost = ResolutionCost {
    objects: Some(ResolutionObjectCost {
        cost: AdditionalCost {
            kind: EffectChoiceKind::Discard,
            filter: SacrificeFilter {
                kinds: 0,
                keywords: Keywords::NONE,
                other: false,
                source_only: false,
                nonland: false,
                tokens: None,
                artifact_enchantment_or_token: false,
                subtype: None,
            },
        },
        count: 1,
    }),
    ..ResolutionCost::FREE
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::MayPayCosts {
                costs: &[DISCARD],
                skip: 1,
            },
            Instruction::Draw(PlayerSet::Controller, 1),
        ],
    }],
    ..CardRules::EMPTY
};
